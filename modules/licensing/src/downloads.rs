//! Download URLs for plugin updates: signed, expiring, and naming the site they were issued to.
//! They are signed like Laravel PHP's relative signed routes (an HMAC of the path and query with
//! the app key), so URLs the old License Manager issued stay valid when it shares the app key.

use hmac::{Hmac, KeyInit, Mac};
use laravel::config::app::App;
use laravel::db;
use laravel::model::{create, update};
use laravel::time::{Dates, ToSpan, civil::Date};
use sha2::Sha256;

use crate::models::{DownloadSiteHit, DownloadUrl, License, Release};

/// The signed URL WordPress downloads an update from.
pub async fn url_for(
    app: &App,
    license: &License,
    product_id: u64,
    activation_id: Option<u64>,
    ttl_hours: i64,
) -> laravel::Result<String> {
    let download = download_url(license.id, product_id).await?;
    let expires = laravel::now().plus(ttl_hours.hours()).timestamp().as_second();

    let query = match activation_id {
        Some(site) => format!("expires={expires}&site={site}"),
        None => format!("expires={expires}"),
    };

    let path = format!("/downloadupdate/{}?{query}", download.slug);

    let key = app
        .key
        .as_deref()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| laravel::Error::msg("Download URLs can't be signed without an APP_KEY."))?;

    Ok(format!(
        "{}{path}&signature={}",
        app.url.trim_end_matches('/'),
        sign(key, &path)
    ))
}

/// Why a download URL may not be used, if it may not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denial {
    Unsigned,
    BadSignature,
    Expired,
}

/// Checks a request's path and raw query against the app's current and previous keys.
pub fn verify(app: &App, path: &str, query: Option<&str>) -> Result<(), Denial> {
    let parts: Vec<&str> = query
        .unwrap_or_default()
        .split('&')
        .filter(|part| !part.is_empty())
        .collect();

    let Some(signature) = parts.iter().find_map(|part| part.strip_prefix("signature=")) else {
        return Err(Denial::Unsigned);
    };

    let signed = parts
        .iter()
        .filter(|part| part.split('=').next() != Some("signature"))
        .copied()
        .collect::<Vec<_>>()
        .join("&");

    let original = format!("{path}?{signed}");
    let original = original.trim_end_matches('?');

    let valid = app
        .key
        .iter()
        .chain(&app.previous_keys)
        .filter(|key| !key.is_empty())
        .any(|key| matches(key, original, signature));

    if !valid {
        return Err(Denial::BadSignature);
    }

    let expires = parts.iter().find_map(|part| part.strip_prefix("expires="));

    match expires.map(str::parse::<i64>) {
        Some(Ok(expires)) if laravel::now().timestamp().as_second() > expires => Err(Denial::Expired),
        _ => Ok(()),
    }
}

/// Counts one download against the daily limit of the site, or of the URL itself when it names
/// no site. False when today's downloads are used up.
pub async fn record(
    download: &DownloadUrl,
    activation_id: Option<u64>,
    release: &Release,
    limit: i64,
) -> laravel::Result<bool> {
    let today = laravel::time::today();

    db::transaction_with_attempts(3, async |_| {
        let taken = match activation_id {
            Some(activation_id) => take_site_hit(download.id, activation_id, today, limit).await?,
            None => take_url_hit(download.id, today, limit).await?,
        };

        if !taken {
            return Ok(false);
        }

        update!(DownloadUrl::query().filter(DownloadUrl::id.eq(download.id)) { total_hits += 1 }).await?;
        update!(Release::query().filter(Release::id.eq(release.id)) { downloads += 1 }).await?;

        Ok(true)
    })
    .await
}

async fn download_url(license_id: u64, product_id: u64) -> laravel::Result<DownloadUrl> {
    let existing =
        DownloadUrl::first_where(DownloadUrl::license_id.eq(license_id) & DownloadUrl::product_id.eq(product_id))
            .await?;

    if let Some(download) = existing {
        return Ok(download);
    }

    // A license's first checks often arrive together: one wins the insert, the rest use its row...
    let created = create!(DownloadUrl {
        slug: DownloadUrl::generate_unique_slug().await?,
        license_id: license_id,
        product_id: product_id,
    })
    .await;

    match created {
        Ok(download) => Ok(download),
        Err(error) => {
            DownloadUrl::first_where(DownloadUrl::license_id.eq(license_id) & DownloadUrl::product_id.eq(product_id))
                .await?
                .ok_or(error)
        }
    }
}

// A new day starts the count again; the conditional increment then can't pass the limit,
// however many downloads race for the last one...
async fn take_site_hit(download_url_id: u64, activation_id: u64, today: Date, limit: i64) -> laravel::Result<bool> {
    if limit <= 0 {
        return Ok(false);
    }

    let hits = || {
        DownloadSiteHit::query().filter(
            DownloadSiteHit::download_url_id.eq(download_url_id) & DownloadSiteHit::activation_id.eq(activation_id),
        )
    };

    if hits().first().await?.is_none() {
        let now = laravel::now().timestamp();

        db::table("download_site_hits")
            .insert_or_ignore([db::values! {
                download_url_id: download_url_id,
                activation_id: activation_id,
                hits_date: today,
                daily_hits: 0,
                created_at: now,
                updated_at: now,
            }])
            .await?;
    }

    update!(hits().filter(DownloadSiteHit::hits_date.ne(today)) { hits_date: today, daily_hits: 0 }).await?;

    let taken = update!(hits().filter(DownloadSiteHit::hits_date.eq(today) & DownloadSiteHit::daily_hits.lt(limit)) {
        daily_hits += 1,
    })
    .await?;

    Ok(taken == 1)
}

async fn take_url_hit(download_url_id: u64, today: Date, limit: i64) -> laravel::Result<bool> {
    if limit <= 0 {
        return Ok(false);
    }

    let url = || DownloadUrl::query().filter(DownloadUrl::id.eq(download_url_id));

    update!(url().filter(DownloadUrl::reset_date.is_null() | DownloadUrl::reset_date.ne(today)) {
        reset_date: today,
        daily_hits: 0,
    })
    .await?;

    let taken = update!(url().filter(DownloadUrl::reset_date.eq(today) & DownloadUrl::daily_hits.lt(limit)) {
        daily_hits += 1,
    })
    .await?;

    Ok(taken == 1)
}

fn sign(key: &str, message: &str) -> String {
    hex::encode(mac(key, message).finalize().into_bytes())
}

fn matches(key: &str, message: &str, signature: &str) -> bool {
    hex::decode(signature).is_ok_and(|signature| mac(key, message).verify_slice(&signature).is_ok())
}

fn mac(key: &str, message: &str) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(message.as_bytes());
    mac
}
