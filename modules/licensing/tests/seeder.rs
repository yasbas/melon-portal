mod support;

use laravel::testing::prelude::*;
use melon_core::models::{Customer, User};
use melon_licensing::models::{HasLicenses, LicenseStatus};
use melon_licensing::seeder;

#[laravel::test(app = support::create)]
async fn the_licensing_seeder_builds_a_demo_customer(app: Application) -> laravel::Result<()> {
    app.seed(seeder::licensing).await;

    let user = User::first_where(User::email.eq("customer@example.com"))
        .await?
        .expect("the demo customer can log in");

    let customer = Customer::first_where(Customer::user_id.eq(user.id))
        .await?
        .expect("the login is linked to a customer");

    let licenses = customer.licenses().get().await?;

    let mut statuses: Vec<(LicenseStatus, bool)> = licenses
        .iter()
        .map(|license| (license.status, license.is_valid()))
        .collect();
    statuses.sort_by_key(|(status, valid)| (format!("{status:?}"), *valid));

    assert_eq!(licenses.len(), 3);
    assert_eq!(
        statuses,
        vec![
            (LicenseStatus::Active, false),
            (LicenseStatus::Active, true),
            (LicenseStatus::Suspended, false),
        ]
    );

    app.assert_database_count("products", 2).await;

    Ok(())
}

// refresh_database refuses to run outside APP_ENV=testing, so this app gets an empty in-memory database...
fn production_app() -> Application {
    support::configure_without_database()
        .with_envs([
            ("APP_ENV", "production"),
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite::memory:"),
        ])
        .create()
}

#[laravel::test(app = production_app)]
async fn the_licensing_seeder_refuses_to_run_in_production() {
    let result = seeder::licensing().await;

    assert!(result.is_err_and(|error| error.to_string().contains("refuse to run in production")));
}
