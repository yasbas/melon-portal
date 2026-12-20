//! A small app that has only the core and licensing modules, as the package-testing docs describe.

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel::view::Html;
use laravel::{inertia, model};
use melon_core::models::User;

#[allow(dead_code)]
pub mod updates;

/// A key for tests only, so download URLs can be signed.
pub const APP_KEY: &str = "base64:0Jam4IlAukXFQcVR7N/1MYBCiFgAFPyjqlnsFY9aGjU=";

/// The old License Manager's address, which installed plugins have baked in.
pub const APP_URL: &str = "https://wpmelon-updates.com/be";

pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    configure_without_database().refresh_database()
}

#[allow(dead_code)]
pub fn configure_without_database() -> ApplicationBuilder {
    // A module has no .env of its own: use SQLite unless CI picks MySQL or Postgres. A SQLite path from
    // the app's settings would point inside this module's directory, so SQLite always gets its own file...
    let connection = std::env::var("DB_CONNECTION").unwrap_or_else(|_| "sqlite".into());
    let url = match connection.as_str() {
        "sqlite" => format!("sqlite://{}/licensing.sqlite?mode=rwc", env!("CARGO_TARGET_TMPDIR")),
        _ => std::env::var("DATABASE_URL").expect("DATABASE_URL is set when DB_CONNECTION is"),
    };

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(melon_core::CoreServiceProvider);
            providers.add(melon_licensing::LicensingServiceProvider);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(TestInertia));
            });
        })
        .with_envs([
            ("DB_CONNECTION", connection.as_str()),
            ("DATABASE_URL", url.as_str()),
            ("APP_ENV", "testing"),
            ("APP_KEY", APP_KEY),
            ("APP_URL", APP_URL),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
        ])
}

struct TestInertia;

// The app's root view lives in the app, so the module's tests render a bare one...
impl inertia::Middleware for TestInertia {
    fn root_view(&self, page: &inertia::RootPage<'_>) -> laravel::Result<Html> {
        Ok(Html::raw(format!(
            "<!DOCTYPE html><html><head>{}</head><body>{}</body></html>",
            page.head(),
            page.body()
        )))
    }
}
