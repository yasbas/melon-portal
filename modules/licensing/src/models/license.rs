use laravel::model::{BelongsTo, Draft, Faker, HasMany, Hooks, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use melon_core::models::{Customer, Product};

use crate::models::Activation;

const KEY_PREFIX: &str = "MELON";
const KEY_GROUPS: usize = 4;
const KEY_GROUP_LENGTH: usize = 5;
const KEY_ATTEMPTS: usize = 5;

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
