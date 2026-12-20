use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::storage;
use laravel::time::Timestamp;

use melon_core::models::Product;

/// A version of a plugin. The update check advertises the product's published release and
/// the download endpoint serves its zip from the local disk.
#[model]
pub struct Release {
    pub id: u64,
    pub product_id: u64,
    pub name: String,
    pub slug: String,
    pub author: String,
    pub author_profile: String,
    pub version: String,
    pub requires: String,
    pub tested: String,
    pub rating: String,
    pub num_ratings: i64,
    pub requires_php: String,
    pub last_updated: Timestamp,
    pub section_description: String,
    pub section_installation: String,
    pub section_changelog: String,
    pub banner_low: String,
    pub banner_high: String,
    #[default]
    pub published: bool,
    #[default]
    pub archived: bool,
    #[default]
    pub downloads: i64,
    pub file_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

impl Release {
    pub const DISK: &str = "local";

    /// The release that is live for a product: published and not archived.
    pub async fn published_for(product_id: u64) -> laravel::Result<Option<Release>> {
        Release::query()
            .filter(Release::product_id.eq(product_id) & Release::published.eq(true) & Release::archived.eq(false))
            .order_by(Release::id)
            .first()
            .await
    }

    pub async fn has_file(&self) -> laravel::Result<bool> {
        match &self.file_path {
            Some(path) => storage::disk(Self::DISK)?.exists(path).await,
            None => Ok(false),
        }
    }
}

#[factory(Release)]
pub struct ReleaseFactory;

impl ReleaseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Release> {
        create!(Release {
            product: Product::factory(),
            name: fake.words(2),
            slug: fake.slug(),
            author: "WPMelon",
            author_profile: "https://wpmelon.com",
            version: "1.0.0",
            requires: "6.0",
            tested: "6.9",
            rating: "100",
            num_ratings: 10,
            requires_php: "7.4",
            last_updated: laravel::now().timestamp(),
            section_description: "Description",
            section_installation: "Installation",
            section_changelog: "Changelog",
            banner_low: "",
            banner_high: "",
        })
    }

    pub fn published(self) -> Self {
        self.state(|release, _| release.published(true))
    }
}
