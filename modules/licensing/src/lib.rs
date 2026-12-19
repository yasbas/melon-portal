//! Licensing: license keys for products, site activations, the JSON API plugins call, the old
//! License Manager's update endpoints that installed WPMelon plugins call, and the admin pages to
//! list and create licenses.

pub mod actions;
pub mod config;
pub mod downloads;
pub mod http;
pub mod models;
pub mod seeder;
pub mod site_host;
pub mod sites;
pub mod updates;

use laravel::auth::Authenticate;
use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use melon_core::modules::{MenuItem, Module};

use crate::http::{
    admin_licenses, legacy_updates, license_api, plugin_updates, throttle_downloads, throttle_license_api,
    update_downloads,
};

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
                route.get("/getupdate", plugin_updates::show);
            });

            route.get("/getupdate", legacy_updates::show);
        });

        // WordPress fetches these, never a browser: no session, cookies or CSRF...
        app.routing().routes(|route| {
            route.middleware(throttle_downloads).group(|route| {
                route.get("/downloadupdate/{slug}", update_downloads::show);
            });
        });
    }
}
