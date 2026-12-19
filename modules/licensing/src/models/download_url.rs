use laravel::model::{BelongsTo, model};
use laravel::str;
use laravel::time::{Timestamp, civil::Date};

use melon_core::models::Product;

use crate::models::{Activation, License};

const SLUG_LENGTH: usize = 8;
const SLUG_ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyz";
const SLUG_ATTEMPTS: usize = 100;

/// The slug of the download URLs handed to one license for one plugin. The daily download
/// limit is counted per site in `download_site_hits`, and here for URLs that name no site.
#[model]
pub struct DownloadUrl {
    pub id: u64,
    pub slug: String,
    pub license_id: u64,
    pub product_id: u64,
    #[default]
    pub daily_hits: i64,
    #[default]
    pub total_hits: i64,
    pub reset_date: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub license: BelongsTo<License>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

impl DownloadUrl {
    pub fn generate_slug() -> String {
        let mut slug = String::with_capacity(SLUG_LENGTH);

        // str::random is uniform over A-Z, a-z and 0-9, so keeping only our characters stays uniform...
        while slug.len() < SLUG_LENGTH {
            slug.extend(
                str::random(32)
                    .chars()
                    .filter(|character| SLUG_ALPHABET.contains(*character)),
            );
        }

        slug.truncate(SLUG_LENGTH);
        slug
    }

    pub async fn generate_unique_slug() -> laravel::Result<String> {
        for _ in 0..SLUG_ATTEMPTS {
            let slug = Self::generate_slug();

            if DownloadUrl::first_where(DownloadUrl::slug.eq(&slug)).await?.is_none() {
                return Ok(slug);
            }
        }

        Err(laravel::Error::msg("Could not generate a unique download slug."))
    }
}

/// One site's downloads through one download URL today.
#[model]
pub struct DownloadSiteHit {
    pub id: u64,
    pub download_url_id: u64,
    pub activation_id: u64,
    pub hits_date: Date,
    #[default]
    pub daily_hits: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub download_url: BelongsTo<DownloadUrl>,
    #[belongs_to]
    pub activation: BelongsTo<Activation>,
}
