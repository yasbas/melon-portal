//! The update check installed WPMelon plugins make, as the old License Manager answers it.
//! Every answer is the WordPress plugin-info shape. `download_msg` is empty when the site may
//! update and a fixed text otherwise: G2 Pro shows it as the license status, so the texts must
//! stay word for word.

use laravel::config::app::App;
use serde::Serialize;

use melon_core::models::Product;

use crate::downloads;
use crate::models::{License, LicenseStatus, Release, SiteStatus};
use crate::sites;

pub const NO_PURCHASE_CODE: &str = "No purchase code provided.";
pub const BANNED: &str = "Banned. Reason: license abuse.";
pub const SUSPENDED: &str =
    "License suspended. Reason: order refunded or payment reversed. Contact support if you believe this is an error.";
pub const NOT_ENTITLED: &str = "License does not have access to this plugin.";
/// G2 Pro and PCF Pro look for "expired" and show their own renewal text.
pub const EXPIRED: &str = "License expired. Renew to get updates and support.";
pub const SITE_LIMIT_REACHED: &str = "License has reached maximum allowed sites. Contact support to add this site.";
pub const SITE_PENDING: &str = "Site pending approval. Contact support.";
pub const SITE_REJECTED: &str = "Site not authorized for this license. Contact support.";
pub const KEY_NOT_FOUND: &str = "Invalid license code: not found.";
/// What the old License Manager says when it can't ask Envato. Unknown CodeCanyon codes get it
/// until the portal looks them up with Envato itself.
pub const SERVER_ERROR: &str = "Server error.";

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct UpdateInfo {
    pub name: String,
    pub slug: String,
    pub author: String,
    pub author_profile: String,
    pub version: String,
    pub requires: String,
    pub tested: String,
    pub rating: serde_json::Value,
    pub num_ratings: i64,
    pub requires_php: String,
    pub last_updated: String,
    pub sections: Sections,
    pub banners: Banners,
    pub download_url: String,
    pub download_msg: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Sections {
    pub description: String,
    pub installation: String,
    pub changelog: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Banners {
    pub low: String,
    pub high: String,
}

impl UpdateInfo {
    /// The answer when there is nothing to offer. An empty version makes the plugin offer no update.
    pub fn none() -> Self {
        Self {
            rating: 0.into(),
            ..Self::default()
        }
    }

    pub fn for_release(release: &Release) -> Self {
        Self {
            name: release.name.clone(),
            slug: release.slug.clone(),
            author: release.author.clone(),
            author_profile: release.author_profile.clone(),
            version: release.version.clone(),
            requires: release.requires.clone(),
            tested: release.tested.clone(),
            rating: release.rating.clone().into(),
            num_ratings: release.num_ratings,
            requires_php: release.requires_php.clone(),
            // The format Laravel PHP gives a date cast...
            last_updated: release.last_updated.strftime("%Y-%m-%dT%H:%M:%S.000000Z").to_string(),
            sections: Sections {
                description: release.section_description.clone(),
                installation: release.section_installation.clone(),
                changelog: release.section_changelog.clone(),
            },
            banners: Banners {
                low: release.banner_low.clone(),
                high: release.banner_high.clone(),
            },
            download_url: String::new(),
            download_msg: String::new(),
        }
    }

    fn with_message(mut self, message: impl Into<String>) -> Self {
        self.download_url = String::new();
        self.download_msg = message.into();
        self
    }
}

pub struct Check<'a> {
    pub app: &'a App,
    pub url_ttl_hours: i64,
}

impl Check<'_> {
    /// Answers an update check for a product by a license key and the site that sent it.
    pub async fn answer(&self, key: &str, site_url: &str, product: &Product) -> laravel::Result<UpdateInfo> {
        let release = match Release::published_for(product.id).await? {
            Some(release) if release.has_file().await? => Some(release),
            _ => None,
        };

        let update = release.as_ref().map_or_else(UpdateInfo::none, UpdateInfo::for_release);

        if key.trim().is_empty() {
            return Ok(update.with_message(NO_PURCHASE_CODE));
        }

        let Some(license) = License::find_by_key(key).await? else {
            return Ok(update.with_message(unknown_key_message(key).await?));
        };

        self.gate(update, &license, site_url, product, release.is_some()).await
    }

    /// Ban, then suspension, then plugin entitlement, then site tracking, then the expiry of a
    /// wpmelon.com license, then the site's status. With nothing to download the gate still runs,
    /// so the message reports the license's real state and the site is still tracked.
    async fn gate(
        &self,
        update: UpdateInfo,
        license: &License,
        site_url: &str,
        product: &Product,
        offer_download: bool,
    ) -> laravel::Result<UpdateInfo> {
        match license.status {
            LicenseStatus::Revoked => return Ok(update.with_message(BANNED)),
            LicenseStatus::Suspended => return Ok(update.with_message(SUSPENDED)),
            LicenseStatus::Active | LicenseStatus::Expired => {}
        }

        if !license.includes_product(product.id).await? {
            return Ok(update.with_message(NOT_ENTITLED));
        }

        let site = sites::track(license, site_url).await?;

        if license.withholds_updates_for_expiry() {
            return Ok(update.with_message(EXPIRED));
        }

        if !site.may_receive_updates() {
            let message = match (site.status, site.is_new) {
                (Some(SiteStatus::Pending), true) => SITE_LIMIT_REACHED,
                (Some(SiteStatus::Pending), false) => SITE_PENDING,
                _ => SITE_REJECTED,
            };

            return Ok(update.with_message(message));
        }

        if !offer_download {
            return Ok(update);
        }

        let url = downloads::url_for(self.app, license, product.id, site.activation_id, self.url_ttl_hours).await?;

        Ok(UpdateInfo {
            download_url: url,
            ..update
        })
    }
}

/// What the old License Manager says about a key it doesn't have: our own custom keys are simply
/// unknown, anything else is checked for the shape of a CodeCanyon purchase code first.
async fn unknown_key_message(key: &str) -> laravel::Result<String> {
    let key = key.trim();

    if is_custom_key(key).await? {
        return Ok(KEY_NOT_FOUND.to_owned());
    }

    if !License::is_envato_code(key) {
        return Ok(syntax_error(key));
    }

    Ok(SERVER_ERROR.to_owned())
}

/// The portal's own `MELON-` keys, or the old License Manager's `{product-slug}-pc-{code}`.
async fn is_custom_key(key: &str) -> laravel::Result<bool> {
    if key.to_ascii_uppercase().starts_with("MELON-") {
        return Ok(true);
    }

    let products = Product::query().get().await?;

    Ok(products.iter().any(|product| {
        key.strip_prefix(&format!("{}-pc-", product.slug)).is_some_and(|code| {
            !code.is_empty()
                && code
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
    }))
}

fn syntax_error(key: &str) -> String {
    let length = key.len();

    if length < 10 {
        return format!("Invalid license code: code is too short ({length} chars).");
    }

    if length > 100 {
        return "Invalid license code: code is too long.".to_owned();
    }

    if !key.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-') {
        return "Invalid license code: contains invalid characters.".to_owned();
    }

    "Invalid license code: format is incorrect.".to_owned()
}
