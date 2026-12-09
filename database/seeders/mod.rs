mod licensing;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

pub use licensing::licensing;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    refuse_in_production()?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    licensing().await?;

    Ok(())
}

// The seeders create demo logins with known passwords...
fn refuse_in_production() -> laravel::Result<()> {
    if laravel::config().app.env.is_production() {
        return Err(laravel::Error::msg(
            "The demo seeders create logins with known passwords and refuse to run in production.",
        ));
    }

    Ok(())
}
