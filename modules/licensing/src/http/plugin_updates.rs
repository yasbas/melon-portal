//! GET /api/v1/getupdate, the update check every current WPMelon plugin makes.

use base64::Engine;
use base64::engine::DecodePaddingMode;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig};
use laravel::config::Section;
use laravel::config::app::App;
use laravel::prelude::*;
use serde_json::json;

use melon_core::models::Product;

use crate::config::PluginUpdates;
use crate::updates::Check;

const DEFAULT_PLUGIN: &str = "wcabe";

#[laravel::query]
pub struct UpdateCheck {
    /// Base64 of "{license key}|{site url}".
    #[default]
    license: String,
    #[default]
    plugin_slug: String,
}

pub async fn show(
    Query(check): Query<UpdateCheck>,
    app: Section<App>,
    updates: Section<PluginUpdates>,
) -> laravel::Result<Response> {
    let (key, site_url) = license_parts(&check.license);

    let slug = match check.plugin_slug.as_str() {
        "" => DEFAULT_PLUGIN.to_owned(),
        slug => slug.to_lowercase(),
    };

    let product = Product::first_where(Product::slug.eq(slug))
        .await?
        .filter(|product| product.active);

    let Some(product) = product else {
        return Ok(
            Json(json!({ "download_url": "", "download_msg": "Plugin not found or not active." })).into_response(),
        );
    };

    let check = Check {
        app: &app,
        url_ttl_hours: updates.url_ttl_hours,
    };

    Ok(Json(check.answer(&key, &site_url, &product).await?).into_response())
}

/// The license key and site URL from the `license` parameter, decoded as leniently as PHP's
/// base64_decode: characters outside the alphabet are skipped, and anything that doesn't decode
/// reads as no key at all.
pub fn license_parts(license: &str) -> (String, String) {
    const LENIENT: GeneralPurpose = GeneralPurpose::new(
        &base64::alphabet::STANDARD,
        GeneralPurposeConfig::new()
            .with_decode_padding_mode(DecodePaddingMode::Indifferent)
            .with_decode_allow_trailing_bits(true),
    );

    let encoded: String = license
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || matches!(character, '+' | '/'))
        .collect();

    let Ok(bytes) = LENIENT.decode(encoded) else {
        return (String::new(), String::new());
    };

    let decoded = String::from_utf8_lossy(&bytes).replace('\u{FFFD}', "?");
    let mut parts = decoded.split('|').map(clean);

    (parts.next().unwrap_or_default(), parts.next().unwrap_or_default())
}

fn clean(part: &str) -> String {
    part.chars()
        .filter(|character| !matches!(character, '\u{0}'..='\u{1F}' | '\u{7F}'))
        .collect::<String>()
        .trim_matches([' ', '\t', '\n', '\r', '\0', '\u{B}'])
        .to_owned()
}
