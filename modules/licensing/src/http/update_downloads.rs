//! GET /downloadupdate/{slug}, where WordPress fetches the zip from a download URL the update check
//! handed out. The license and the site are checked again on every download, so banning,
//! suspending or rejecting a site stops its URLs at once.

use laravel::config::Section;
use laravel::config::app::App;
use laravel::prelude::*;
use laravel::storage;

use melon_core::models::Product;

use crate::config::PluginUpdates;
use crate::downloads;
use crate::models::{Activation, DownloadUrl, License, LicenseStatus, Release, SiteStatus};

const LINK_NO_LONGER_VALID: &str = "Access denied - download link expired or no longer valid. Check for updates again.";

pub async fn show(
    Params(slug): Params<String>,
    app: Section<App>,
    updates: Section<PluginUpdates>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(download) = DownloadUrl::first_where(DownloadUrl::slug.eq(slug.to_lowercase())).await? else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };

    let license = License::find_or_fail(download.license_id).await?;
    let product = Product::find_or_fail(download.product_id).await?;

    if let Some(reason) = refusal(&license, &product).await? {
        return Ok(forbidden(reason));
    }

    let Some(activation_id) = site_of_url(&app, &license, &request).await? else {
        return Ok(forbidden(LINK_NO_LONGER_VALID));
    };

    let release = match Release::published_for(product.id).await? {
        Some(release) if release.has_file().await? => release,
        _ => return Ok(StatusCode::NOT_FOUND.into_response()),
    };

    if !downloads::record(&download, activation_id, &release, updates.downloads_daily_limit).await? {
        return Ok((StatusCode::SERVICE_UNAVAILABLE, "Service temporarily unavailable").into_response());
    }

    let path = release.file_path.as_deref().unwrap_or_default();

    Ok(storage::disk(Release::DISK)?
        .download(path)?
        .name(format!("{}.zip", product.slug))
        .into_response())
}

/// Why the license may not download the plugin any more, checked before the URL itself.
async fn refusal(license: &License, product: &Product) -> laravel::Result<Option<&'static str>> {
    let reason = if license.status == LicenseStatus::Revoked {
        "Access denied - license banned"
    } else if license.status == LicenseStatus::Suspended {
        "Access denied - license suspended (refund/chargeback)"
    } else if license.withholds_updates_for_expiry() {
        "Access denied - license expired. Renew to get updates and support."
    } else if !product.active {
        "Plugin is not active."
    } else if !license.includes_product(product.id).await? {
        "Access denied - plugin not enabled for this license"
    } else {
        return Ok(None);
    };

    Ok(Some(reason))
}

/// The site the URL was issued to, read now so rejecting or removing the site revokes the URL.
/// Some(None) for a valid URL issued to a local install, None when the URL may not be used.
async fn site_of_url(app: &App, license: &License, request: &Request) -> laravel::Result<Option<Option<u64>>> {
    if downloads::verify(app, request.path(), request.uri().query()).is_err() {
        return Ok(None);
    }

    let site = request
        .uri()
        .query()
        .unwrap_or_default()
        .split('&')
        .find_map(|part| part.strip_prefix("site="));

    let Some(site) = site else {
        return Ok(Some(None));
    };

    let activation_id = site.parse::<u64>().unwrap_or_default();

    let approved = Activation::query()
        .filter(
            Activation::id.eq(activation_id)
                & Activation::license_id.eq(license.id)
                & Activation::status.eq(SiteStatus::Approved),
        )
        .exists()
        .await?;

    Ok(approved.then_some(Some(activation_id)))
}

fn forbidden(reason: &'static str) -> Response {
    (StatusCode::FORBIDDEN, reason).into_response()
}
