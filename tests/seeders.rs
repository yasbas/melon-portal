use app::models::{Customer, License, LicenseStatus, User};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_licensing_seeder_builds_a_demo_customer(app: Application) -> laravel::Result<()> {
    app.seed(seeders::licensing).await;

    let user = User::first_where(User::email.eq("customer@example.com"))
        .await?
        .expect("the demo customer can log in");

    let customer = Customer::query()
        .with(Customer::licenses)
        .filter(Customer::user_id.eq(user.id))
        .first()
        .await?
        .expect("the login is linked to a customer");

    let mut statuses: Vec<(LicenseStatus, bool)> = customer
        .licenses
        .iter()
        .map(|license| (license.status, license.is_valid()))
        .collect();
    statuses.sort_by_key(|(status, valid)| (format!("{status:?}"), *valid));

    assert_eq!(customer.licenses.len(), 3);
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

#[laravel::test]
async fn the_default_seeder_runs(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.assert_database_count("users", 2).await;
    app.assert_database_count("customers", 1).await;
    app.assert_database_count("licenses", 3).await;
    assert_eq!(License::query().count().await?, 3);

    Ok(())
}

// refresh_database refuses to run outside APP_ENV=testing, so this app uses an empty in-memory database instead...
fn production_app() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "production"),
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
        ])
        .create()
}

#[laravel::test(app = production_app)]
async fn the_demo_seeders_refuse_to_run_in_production(app: Application) {
    assert!(laravel::config().app.env.is_production());

    for command in ["db:seed --force", "db:seed licensing --force"] {
        app.command(command)
            .await
            .assert_failed()
            .assert_error_output_contains("refuse to run in production");
    }
}
