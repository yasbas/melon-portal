use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::License;

#[model]
pub struct Activation {
    pub id: u64,
    pub license_id: u64,
    pub site_url: String,
    pub activated_at: Timestamp,
    pub last_checked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub license: BelongsTo<License>,
}

impl Activation {
    /// Reduces a site address to the form we store and compare: lowercase, no scheme,
    /// no "www.", no trailing slash, but with the path kept for WordPress in a subfolder.
    pub fn normalize_site_url(site_url: &str) -> Option<String> {
        let site = site_url.trim().to_lowercase();
        let site = site.split(['?', '#']).next().unwrap_or_default();
        let site = site.split_once("://").map_or(site, |(_, rest)| rest);
        let site = site.strip_prefix("www.").unwrap_or(site);
        let site = site.trim_end_matches('/');

        let host = site.split('/').next().unwrap_or_default();

        if host.is_empty() || host.contains(char::is_whitespace) {
            return None;
        }

        Some(site.to_string())
    }
}

#[factory(Activation)]
pub struct ActivationFactory;

impl ActivationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Activation> {
        create!(Activation {
            license: License::factory(),
            site_url: fake.unique().slug() + ".example.com",
            activated_at: laravel::now().timestamp(),
        })
    }
}
