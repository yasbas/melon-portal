use laravel::db::seeder;
use laravel::model::create;

use melon_core::seeding::refuse_in_production;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    refuse_in_production()?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    #[cfg(feature = "licensing")]
    melon_licensing::seeder::licensing().await?;

    Ok(())
}
