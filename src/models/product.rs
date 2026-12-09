use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::License;

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub current_version: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub licenses: HasMany<License>,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.words(2),
            slug: fake.unique().slug(),
            current_version: "1.0.0",
        })
    }
}
