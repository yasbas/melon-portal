use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_default_seeder_runs(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    if cfg!(feature = "licensing") {
        app.assert_database_count("users", 2).await;
        app.assert_database_count("customers", 1).await;
        app.assert_database_count("licenses", 3).await;
    } else {
        app.assert_database_count("users", 1).await;
        app.assert_database_count("customers", 0).await;
    }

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

    app.command("db:seed --force")
        .await
        .assert_failed()
        .assert_error_output_contains("refuse to run in production");
}
