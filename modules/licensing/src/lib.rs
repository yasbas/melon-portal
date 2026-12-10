//! Licensing: license keys for products, site activations, the JSON API plugins call,
//! and the admin pages to list and create licenses.

pub mod actions;
pub mod config;
pub mod http;
pub mod models;
pub mod seeder;

use laravel::auth::Authenticate;
use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use melon_core::modules::{MenuItem, Module};

use crate::http::{admin_licenses, license_api, throttle_license_api};

laravel::db::migrations!(fn migrations = "database/migrations");

/// What the app needs to know about this module to show its pages and menu items.
pub const MODULE: Module = Module {
    name: "licensing",
    pages: "modules/licensing/resources/js/pages",
    admin_menu: &[MenuItem {
        label: "Licenses",
        href: "/admin/licenses",
    }],
};

pub struct LicensingServiceProvider;

impl ServiceProvider for LicensingServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());

        app.routing().web(|route| {
            route.middleware(Authenticate).group(|route| {
                route.get("/admin/licenses", admin_licenses::index);
                route.get("/admin/licenses/create", admin_licenses::create);
                route.post("/admin/licenses", admin_licenses::store);
            });
        });

        app.routing().api(|route| {
            route.prefix("/v1").middleware(throttle_license_api).group(|route| {
                route.post("/licenses/activate", license_api::activate);
                route.post("/licenses/deactivate", license_api::deactivate);
                route.post("/licenses/check", license_api::check);
            });
        });
    }
}
