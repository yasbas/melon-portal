use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{self as licensing, Outcome, Refusal};
use crate::models::Activation;

#[laravel::input]
#[validate(anyone)]
pub struct Activate {
    #[transform(uppercase)]
    #[validate(required, max_length(64))]
    license_key: String,
    #[validate(required, max_length(255))]
    product_slug: String,
    #[validate(required, max_length(255))]
    site_url: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct Deactivate {
    #[transform(uppercase)]
    #[validate(required, max_length(64))]
    license_key: String,
    #[validate(required, max_length(255))]
    site_url: String,
}

pub async fn activate(Valid(input): Valid<Activate>) -> laravel::Result<Response> {
    let site_url = normalized_site_url(&input.site_url)?;

    respond(licensing::activate(&input.license_key, &input.product_slug, &site_url).await?)
}

pub async fn deactivate(Valid(input): Valid<Deactivate>) -> laravel::Result<Response> {
    let site_url = normalized_site_url(&input.site_url)?;

    respond(licensing::deactivate(&input.license_key, &site_url).await?)
}

pub async fn check(Valid(input): Valid<Activate>) -> laravel::Result<Response> {
    let site_url = normalized_site_url(&input.site_url)?;

    respond(licensing::check(&input.license_key, &input.product_slug, &site_url).await?)
}

fn normalized_site_url(site_url: &str) -> laravel::Result<String> {
    match Activation::normalize_site_url(site_url) {
        Some(site_url) => Ok(site_url),
        None => invalid!(site_url => "The site url field must be a site address."),
    }
}

fn respond(outcome: Outcome) -> laravel::Result<Response> {
    let response = match outcome {
        Ok(state) => Json(state).into_response(),
        Err(refusal) => (
            status(refusal),
            Json(json!({ "valid": false, "error": refusal.code(), "message": refusal.message() })),
        )
            .into_response(),
    };

    Ok(response)
}

fn status(refusal: Refusal) -> StatusCode {
    match refusal {
        Refusal::InvalidKey | Refusal::NotActivated => StatusCode::NOT_FOUND,
        Refusal::ProductMismatch | Refusal::Expired | Refusal::Suspended | Refusal::Revoked => StatusCode::FORBIDDEN,
        Refusal::SiteLimitReached => StatusCode::CONFLICT,
    }
}
