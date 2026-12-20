//! What a plugin may do with a license key: activate a site, deactivate it, or check it.
//! The HTTP handlers (and later a compatibility layer for the old License Manager API) call these.

use laravel::db;
use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Activation, License, LicenseStatus, SiteStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    InvalidKey,
    ProductMismatch,
    Expired,
    Suspended,
    Revoked,
    SiteLimitReached,
    NotActivated,
}

impl Refusal {
    pub fn code(self) -> &'static str {
        match self {
            Refusal::InvalidKey => "invalid_key",
            Refusal::ProductMismatch => "product_mismatch",
            Refusal::Expired => "expired",
            Refusal::Suspended => "suspended",
            Refusal::Revoked => "revoked",
            Refusal::SiteLimitReached => "site_limit_reached",
            Refusal::NotActivated => "not_activated",
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Refusal::InvalidKey => "This license key does not exist.",
            Refusal::ProductMismatch => "This license key is for a different product.",
            Refusal::Expired => "This license has expired.",
            Refusal::Suspended => "This license is suspended.",
            Refusal::Revoked => "This license has been revoked.",
            Refusal::SiteLimitReached => "This license is already active on the maximum number of sites.",
            Refusal::NotActivated => "This license is not active on this site.",
        }
    }
}

/// What a plugin is told about a license after a successful call. No customer details.
#[derive(Clone, Debug, Serialize)]
pub struct LicenseState {
    pub valid: bool,
    pub status: LicenseStatus,
    pub expires_at: Option<Timestamp>,
    pub site_limit: i64,
    pub activations_used: u64,
    pub activated: bool,
}

pub type Outcome = Result<LicenseState, Refusal>;

pub async fn activate(key: &str, product_slug: &str, site_url: &str) -> laravel::Result<Outcome> {
    let license = match usable_license(key, product_slug).await? {
        Ok(license) => license,
        Err(refusal) => return Ok(Err(refusal)),
    };

    let license_id = license.id;
    let site_limit = license.site_limit;

    let activated = db::transaction_with_attempts(3, async |_| {
        lock_license(license_id).await?;

        if find_activation(license_id, site_url).await?.is_some() {
            return Ok(true);
        }

        let used = approved_activations(license_id).count().await?;

        if used >= site_limit as u64 {
            return Ok(false);
        }

        create!(Activation {
            license_id: license_id,
            site_url: site_url,
            activated_at: laravel::now().timestamp(),
        })
        .await?;

        Ok(true)
    })
    .await?;

    if !activated {
        return Ok(Err(Refusal::SiteLimitReached));
    }

    Ok(Ok(state(&license, true).await?))
}

pub async fn deactivate(key: &str, site_url: &str) -> laravel::Result<Outcome> {
    let Some(license) = find_license(key).await? else {
        return Ok(Err(Refusal::InvalidKey));
    };

    let Some(activation) = find_activation(license.id, site_url).await? else {
        return Ok(Err(Refusal::NotActivated));
    };

    activation.delete().await?;

    Ok(Ok(state(&license, false).await?))
}

pub async fn check(key: &str, product_slug: &str, site_url: &str) -> laravel::Result<Outcome> {
    let license = match usable_license(key, product_slug).await? {
        Ok(license) => license,
        Err(refusal) => return Ok(Err(refusal)),
    };

    let Some(mut activation) = find_activation(license.id, site_url).await? else {
        return Ok(Err(Refusal::NotActivated));
    };

    update!(activation {
        last_checked_at: laravel::now().timestamp()
    })
    .await?;

    Ok(Ok(state(&license, true).await?))
}

async fn usable_license(key: &str, product_slug: &str) -> laravel::Result<Result<License, Refusal>> {
    let Some(license) = find_license(key).await? else {
        return Ok(Err(Refusal::InvalidKey));
    };

    if license.product.slug != product_slug {
        return Ok(Err(Refusal::ProductMismatch));
    }

    let refusal = match license.effective_status() {
        LicenseStatus::Active => return Ok(Ok(license)),
        LicenseStatus::Expired => Refusal::Expired,
        LicenseStatus::Suspended => Refusal::Suspended,
        LicenseStatus::Revoked => Refusal::Revoked,
    };

    Ok(Err(refusal))
}

async fn find_license(key: &str) -> laravel::Result<Option<License>> {
    License::query()
        .with(License::product)
        .filter(License::key.eq(key))
        .first()
        .await
}

async fn find_activation(license_id: u64, site_url: &str) -> laravel::Result<Option<Activation>> {
    Activation::query()
        .filter(Activation::license_id.eq(license_id) & Activation::site_url.eq(site_url))
        .first()
        .await
}

// Sites waiting for approval (from the old update API) don't take a slot...
fn approved_activations(license_id: u64) -> laravel::db::Builder<Activation> {
    Activation::query().filter(Activation::license_id.eq(license_id) & Activation::status.eq(SiteStatus::Approved))
}

// A write to the license row makes concurrent activations of the same license wait for each other:
// it takes the row lock on PostgreSQL and MySQL, and SQLite's single write lock...
pub(crate) async fn lock_license(license_id: u64) -> laravel::Result<()> {
    db::query!("UPDATE licenses SET id = id WHERE id = {license_id}")
        .update()
        .await?;

    Ok(())
}

async fn state(license: &License, activated: bool) -> laravel::Result<LicenseState> {
    let activations_used = approved_activations(license.id).count().await?;

    Ok(LicenseState {
        valid: license.is_valid(),
        status: license.effective_status(),
        expires_at: license.expires_at,
        site_limit: license.site_limit,
        activations_used,
        activated,
    })
}
