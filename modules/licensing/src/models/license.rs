use laravel::db::{self, col};
use laravel::model::{BelongsTo, Draft, Faker, HasMany, Hooks, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str;
use laravel::time::{Timestamp, ToSpan, tz::TimeZone};
use serde::{Deserialize, Serialize};

use melon_core::models::{Customer, Product};

use crate::models::Activation;

const KEY_PREFIX: &str = "MELON";
const KEY_GROUPS: usize = 4;
const KEY_GROUP_LENGTH: usize = 5;
const KEY_ATTEMPTS: usize = 5;

/// Old WCABE licenses sold outside CodeCanyon. Like CodeCanyon licenses, they keep getting updates
/// after support ends.
const LEGACY_CUSTOM_PREFIX: &str = "wcabe-pc-";

// No 0/O or 1/I/L, so keys survive being read out loud or retyped...
const KEY_ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum LicenseStatus {
    Active,
    Suspended,
    Expired,
    Revoked,
}

#[model(hooks)]
pub struct License {
    pub id: u64,
    #[default]
    pub key: String,
    pub customer_id: u64,
    pub product_id: u64,
    #[default]
    pub status: LicenseStatus,
    pub expires_at: Option<Timestamp>,
    #[default]
    pub site_limit: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[has_many]
    pub activations: HasMany<Activation>,
}

impl License {
    /// The stored status, except that a license past its expiry date counts as expired.
    pub fn effective_status(&self) -> LicenseStatus {
        if self.expires_at.is_some_and(|expires_at| expires_at.is_past()) {
            LicenseStatus::Expired
        } else {
            self.status
        }
    }

    pub fn is_valid(&self) -> bool {
        self.effective_status() == LicenseStatus::Active
    }

    /// Finds a license by its key as a plugin sends it. CodeCanyon and old custom codes are stored
    /// in lower case and the portal's own keys in upper case, so both spellings are tried.
    pub async fn find_by_key(key: &str) -> laravel::Result<Option<License>> {
        let spellings = [key.to_owned(), key.to_lowercase(), key.to_uppercase()];

        License::query().filter(License::key.is_in(spellings)).first().await
    }

    /// A CodeCanyon purchase code: `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` of word characters.
    pub fn is_envato_code(code: &str) -> bool {
        let groups: Vec<&str> = code.split('-').collect();

        groups.len() == 5
            && groups.iter().zip([8, 4, 4, 4, 12]).all(|(group, length)| {
                group.len() == length && group.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            })
    }

    /// Licenses sold on wpmelon.com get plugin updates only while their support is active.
    /// CodeCanyon licenses and old `wcabe-pc-` licenses keep getting them after support ends.
    pub fn requires_active_support_for_updates(&self) -> bool {
        !Self::is_envato_code(&self.key) && !self.key.starts_with(LEGACY_CUSTOM_PREFIX)
    }

    /// Support ends with its last calendar day in UTC: the expiry day itself still counts.
    pub fn support_expired(&self) -> bool {
        self.status == LicenseStatus::Expired
            || self
                .expires_at
                .is_some_and(|expires_at| TimeZone::UTC.to_datetime(expires_at).date() < laravel::time::today())
    }

    /// The one rule the update check and the download share: a wpmelon.com license whose support
    /// has expired gets no download URL, and a URL issued before it expired stops working.
    pub fn withholds_updates_for_expiry(&self) -> bool {
        self.requires_active_support_for_updates() && self.support_expired()
    }

    /// Whether the license may update a plugin: its own product, or an add-on bought for it.
    pub async fn includes_product(&self, product_id: u64) -> laravel::Result<bool> {
        if self.product_id == product_id {
            return Ok(true);
        }

        db::table("license_products")
            .filter(col("license_id").eq(self.id) & col("product_id").eq(product_id))
            .exists()
            .await
    }

    pub async fn add_product(&self, product_id: u64) -> laravel::Result<()> {
        db::table("license_products")
            .insert_or_ignore([db::values! {
                license_id: self.id,
                product_id: product_id,
                created_at: laravel::now().timestamp(),
                updated_at: laravel::now().timestamp(),
            }])
            .await?;

        Ok(())
    }

    pub fn generate_key() -> String {
        let mut characters = String::with_capacity(KEY_GROUPS * KEY_GROUP_LENGTH);

        // str::random is uniform over A-Z, a-z and 0-9, so keeping only our characters stays uniform...
        while characters.len() < KEY_GROUPS * KEY_GROUP_LENGTH {
            characters.extend(
                str::random(32)
                    .chars()
                    .filter(|character| KEY_ALPHABET.contains(*character)),
            );
        }

        let groups = characters.as_bytes()[..KEY_GROUPS * KEY_GROUP_LENGTH]
            .chunks(KEY_GROUP_LENGTH)
            .map(|group| std::str::from_utf8(group).expect("key characters are ASCII"));

        std::iter::once(KEY_PREFIX).chain(groups).collect::<Vec<_>>().join("-")
    }

    async fn generate_unique_key() -> laravel::Result<String> {
        for _ in 0..KEY_ATTEMPTS {
            let key = Self::generate_key();

            if License::first_where(License::key.eq(&key)).await?.is_none() {
                return Ok(key);
            }
        }

        Err(laravel::Error::msg("Could not generate a unique license key."))
    }
}

impl Hooks for License {
    async fn creating(license: &mut Draft<Self>) -> laravel::Result<()> {
        if license.get(License::key).is_none() {
            license.set(License::key, License::generate_unique_key().await?);
        }

        Ok(())
    }
}

/// The core models can't know about licenses, so this module adds the queries to them.
/// Unlike a real relationship it can't be eager-loaded with `.with(..)`.
pub trait HasLicenses {
    fn licenses(&self) -> laravel::db::Builder<License>;
}

impl HasLicenses for Customer {
    fn licenses(&self) -> laravel::db::Builder<License> {
        License::query().filter(License::customer_id.eq(self.id))
    }
}

impl HasLicenses for Product {
    fn licenses(&self) -> laravel::db::Builder<License> {
        License::query().filter(License::product_id.eq(self.id))
    }
}

#[factory(License)]
pub struct LicenseFactory;

impl LicenseFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<License> {
        create!(License {
            customer: Customer::factory(),
            product: Product::factory(),
            expires_at: laravel::now().plus(1.year()).timestamp(),
        })
    }

    pub fn lifetime(self) -> Self {
        self.state(|license, _| license.expires_at(None::<Timestamp>))
    }

    pub fn expired(self) -> Self {
        self.state(|license, _| license.expires_at(laravel::now().minus(1.day()).timestamp()))
    }

    pub fn suspended(self) -> Self {
        self.state(|license, _| license.status(LicenseStatus::Suspended))
    }

    pub fn revoked(self) -> Self {
        self.state(|license, _| license.status(LicenseStatus::Revoked))
    }
}
