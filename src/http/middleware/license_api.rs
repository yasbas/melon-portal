use laravel::config::Section;
use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::config::license_api::LicenseApi;

/// Limits each IP address so license keys can't be guessed by brute force.
#[middleware]
pub async fn throttle_license_api(api: Section<LicenseApi>, request: Request, next: Next) -> laravel::Result<Response> {
    Throttle::per_minute(api.rate_limit)
        .bucket("license-api")
        .handle(request, next)
        .await
}
