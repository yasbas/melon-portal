use laravel::db::seeder;
use laravel::model::create;

use melon_core::models::{Customer, Product, User};
use melon_core::seeding::refuse_in_production;

use crate::models::License;

/// A customer who can log in, two products and three licenses in different states.
#[seeder]
pub async fn licensing() -> laravel::Result<()> {
    refuse_in_production()?;

    let user = create!(User::factory() {
        name: "Demo Customer",
        email: "customer@example.com",
    })
    .await?;

    let customer = create!(Customer::factory() {
        name: &user.name,
        email: &user.email,
        user: &user,
    })
    .await?;

    let plugin = create!(Product::factory() {
        name: "Demo Plugin",
        slug: "demo-plugin",
        current_version: "2.0.0",
    })
    .await?;

    let add_on = create!(Product::factory() {
        name: "Demo Add-on",
        slug: "demo-add-on",
        current_version: "1.0.0",
    })
    .await?;

    License::factory()
        .lifetime()
        .for_(License::customer, &customer)
        .for_(License::product, &plugin)
        .create()
        .await?;

    License::factory()
        .expired()
        .for_(License::customer, &customer)
        .for_(License::product, &add_on)
        .create()
        .await?;

    License::factory()
        .suspended()
        .for_(License::customer, &customer)
        .for_(License::product, &plugin)
        .create()
        .await?;

    Ok(())
}
