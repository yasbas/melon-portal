use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::license_api;
use crate::http::middleware::throttle_license_api;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/v1").middleware(throttle_license_api).group(|route| {
        route.post("/licenses/activate", license_api::activate);
        route.post("/licenses/deactivate", license_api::deactivate);
        route.post("/licenses/check", license_api::check);
    });
}
