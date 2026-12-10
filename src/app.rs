use std::collections::BTreeMap;

use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::{modules, routes};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(melon_core::CoreServiceProvider);
            #[cfg(feature = "licensing")]
            providers.add(melon_licensing::LicensingServiceProvider);
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_views(|views, _| {
            views.share("module_pages", module_pages());
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

// The root view needs to know where each module keeps its React pages...
fn module_pages() -> BTreeMap<&'static str, &'static str> {
    modules::enabled()
        .iter()
        .map(|module| (module.name, module.pages))
        .collect()
}

pub fn create() -> Application {
    configure().create()
}
