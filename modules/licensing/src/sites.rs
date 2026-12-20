//! Tracking the sites that ask for updates. A site gets "activated" on its first update check:
//! it takes one of the license's sites while there is room, otherwise it waits as pending.

use laravel::db;
use laravel::model::{create, update};
use laravel::time::{Dates, ToSpan};

use crate::actions::lock_license;
use crate::models::{Activation, License, SiteStatus};
use crate::site_host::{self, SiteKind};

/// A known site's activity is written at most this often, so most update checks write nothing.
const ACTIVITY_INTERVAL_MINUTES: i64 = 60;

/// What an update check learned about the site asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrackedSite {
    /// None for a local install, which is served without a stored site.
    pub status: Option<SiteStatus>,
    pub is_new: bool,
    pub activation_id: Option<u64>,
}

impl TrackedSite {
    /// An allowlist, so a status nobody has heard of withholds the update...
    pub fn may_receive_updates(&self) -> bool {
        matches!(self.status, None | Some(SiteStatus::Approved))
    }
}

pub async fn track(license: &License, site_url: &str) -> laravel::Result<TrackedSite> {
    let kind = site_host::classify(site_url);

    let Some(host) = site_host::normalize(site_url).filter(|_| kind != SiteKind::Local) else {
        return track_local(license, site_url).await;
    };

    if let Some(activation) = find(license.id, &host).await? {
        return touch(activation).await;
    }

    let license_id = license.id;
    let site_limit = license.site_limit;

    db::transaction_with_attempts(3, async |_| {
        lock_license(license_id).await?;

        if let Some(activation) = find(license_id, &host).await? {
            return touch(activation).await;
        }

        let status = status_for_new_site(license_id, site_limit, kind).await?;
        let now = laravel::now().timestamp();

        let activation = create!(Activation {
            license_id: license_id,
            site_url: &host,
            activated_at: now,
            last_checked_at: now,
            status: status,
            total_requests: 1,
        })
        .await?;

        Ok(TrackedSite {
            status: Some(status),
            is_new: true,
            activation_id: Some(activation.id),
        })
    })
    .await
}

/// A local install takes no site and writes nothing. Only a site support rejected keeps blocking.
async fn track_local(license: &License, site_url: &str) -> laravel::Result<TrackedSite> {
    let rejected = match site_host::normalize(site_url) {
        Some(host) => find(license.id, &host)
            .await?
            .is_some_and(|activation| activation.status == SiteStatus::Rejected),
        None => false,
    };

    Ok(TrackedSite {
        status: rejected.then_some(SiteStatus::Rejected),
        is_new: false,
        activation_id: None,
    })
}

/// Live and staging sites are counted apart: live ones against the site limit, staging ones
/// against their own free pool.
async fn status_for_new_site(license_id: u64, site_limit: i64, kind: SiteKind) -> laravel::Result<SiteStatus> {
    let approved = Activation::query()
        .filter(Activation::license_id.eq(license_id) & Activation::status.eq(SiteStatus::Approved))
        .get()
        .await?;

    let count = |wanted: SiteKind| {
        approved
            .iter()
            .filter(|activation| {
                site_host::kind_for(&activation.site_url, activation.kind_override.as_deref()) == wanted
            })
            .count() as i64
    };

    let full = match kind {
        SiteKind::Staging => count(SiteKind::Staging) >= site_host::staging_allowance(site_limit),
        _ => count(SiteKind::Live) >= site_limit,
    };

    Ok(if full {
        SiteStatus::Pending
    } else {
        SiteStatus::Approved
    })
}

/// Counts a request against a known site, at most once an hour. The age test is repeated in the
/// UPDATE, so two checks that both read the site as stale count it once.
async fn touch(activation: Activation) -> laravel::Result<TrackedSite> {
    let cutoff = laravel::now().minus(ACTIVITY_INTERVAL_MINUTES.minutes()).timestamp();

    if activation.last_checked_at.is_none_or(|last| last < cutoff) {
        update!(Activation::query().filter(
            Activation::id.eq(activation.id)
                & (Activation::last_checked_at.is_null() | Activation::last_checked_at.lt(cutoff))
        ) {
            last_checked_at: laravel::now().timestamp(),
            total_requests += 1,
        })
        .await?;
    }

    Ok(TrackedSite {
        status: Some(activation.status),
        is_new: false,
        activation_id: Some(activation.id),
    })
}

async fn find(license_id: u64, host: &str) -> laravel::Result<Option<Activation>> {
    Activation::query()
        .filter(Activation::license_id.eq(license_id) & Activation::site_url.eq(host))
        .first()
        .await
}
