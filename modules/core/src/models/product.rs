use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub current_version: String,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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

    pub fn inactive(self) -> Self {
        self.state(|product, _| product.active(false))
    }
}
