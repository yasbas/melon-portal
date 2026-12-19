//! Helpers for the tests of the old update endpoints.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::model::create;
use laravel::storage;
use melon_core::models::Product;
use melon_licensing::models::{License, Release};

use super::APP_URL;

pub const ZIP: &[u8] = b"PK\x03\x04 a plugin zip";

pub async fn product(slug: &str) -> laravel::Result<Product> {
    create!(Product::factory() { slug: slug }).await
}

/// A published release of the product, with its zip on a fake local disk.
pub async fn published_release(product: &Product, version: &str) -> laravel::Result<Release> {
    storage::fake(Release::DISK)?;

    let path = format!("releases/{}-{version}.zip", product.slug);
    storage::disk(Release::DISK)?.put(&path, ZIP.to_vec()).await?;

    create!(Release::factory().published() {
        product: product,
        version: version,
        file_path: path,
    })
    .await
}

/// A license with room for a few sites.
pub async fn license(product: &Product, key: &str) -> laravel::Result<License> {
    create!(License::factory() { product: product, key: key, site_limit: 5 }).await
}

/// The `license` parameter plugins send: base64 of "{key}|{site url}".
pub fn license_param(key: &str, site_url: &str) -> String {
    STANDARD.encode(format!("{key}|{site_url}"))
}

pub fn getupdate(key: &str, site_url: &str, plugin_slug: &str) -> String {
    let license = license_param(key, site_url);
    let license = license.replace('+', "%2B").replace('/', "%2F").replace('=', "%3D");

    format!("/api/v1/getupdate?license={license}&plugin_slug={plugin_slug}")
}

/// The path to request for a download URL the update check handed out.
pub fn path_of(download_url: &str) -> String {
    download_url
        .strip_prefix(APP_URL)
        .unwrap_or_else(|| panic!("{download_url} starts with {APP_URL}"))
        .to_owned()
}
