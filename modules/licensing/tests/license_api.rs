mod support;

use laravel::model::create;
use laravel::testing::prelude::*;
use melon_core::models::{Customer, Product};
use melon_licensing::models::{Activation, License};

async fn license_for(product: &Product) -> laravel::Result<License> {
    License::factory().for_(License::product, product).create().await
}

async fn product() -> laravel::Result<Product> {
    create!(Product::factory() { slug: "demo-plugin" }).await
}

fn body(key: &str, site_url: &str) -> serde_json::Value {
    json!({ "license_key": key, "product_slug": "demo-plugin", "site_url": site_url })
}

#[laravel::test(app = support::create)]
async fn a_site_can_be_activated(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = create!(License::factory() { product: &product, site_limit: 2 }).await?;

    app.post("/api/v1/licenses/activate")
        .json(body(&license.key, "https://www.Example.com/"))
        .await
        .assert_ok()
        .assert_json(json!({
            "valid": true,
            "status": "active",
            "expires_at": license.expires_at,
            "site_limit": 2,
            "activations_used": 1,
            "activated": true,
        }));

    app.assert_database_has(
        "activations",
        json!({ "license_id": license.id, "site_url": "example.com" }),
    )
    .await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn the_key_is_matched_without_regard_to_case(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = license_for(&product).await?;

    app.post("/api/v1/licenses/activate")
        .json(body(&license.key.to_lowercase(), "example.com"))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test(app = support::create)]
async fn activating_the_same_site_again_does_not_use_another_slot(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = license_for(&product).await?;

    for site_url in ["https://example.com", "http://www.example.com/", "EXAMPLE.COM"] {
        app.post("/api/v1/licenses/activate")
            .json(body(&license.key, site_url))
            .await
            .assert_ok()
            .assert_json_path("activations_used", 1);
    }

    app.assert_database_count("activations", 1).await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_lifetime_license_reports_no_expiry(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = License::factory()
        .lifetime()
        .for_(License::product, &product)
        .create()
        .await?;

    app.post("/api/v1/licenses/activate")
        .json(body(&license.key, "example.com"))
        .await
        .assert_ok()
        .assert_json_path("expires_at", serde_json::Value::Null);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn activation_stops_at_the_site_limit(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = license_for(&product).await?;

    app.post("/api/v1/licenses/activate")
        .json(body(&license.key, "first.example.com"))
        .await
        .assert_ok();

    app.post("/api/v1/licenses/activate")
        .json(body(&license.key, "second.example.com"))
        .await
        .assert_status(409)
        .assert_json(json!({
            "valid": false,
            "error": "site_limit_reached",
            "message": "This license is already active on the maximum number of sites.",
        }));

    app.assert_database_count("activations", 1).await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn two_simultaneous_activations_cannot_both_take_the_last_slot(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = license_for(&product).await?;

    let first_body = body(&license.key, "first.example.com");
    let second_body = body(&license.key, "second.example.com");
    let (first, second) = tokio::join!(
        app.post("/api/v1/licenses/activate").json(first_body),
        app.post("/api/v1/licenses/activate").json(second_body),
    );

    let mut statuses = [first.status().as_u16(), second.status().as_u16()];
    statuses.sort();

    assert_eq!(statuses, [200, 409]);
    app.assert_database_count("activations", 1).await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn an_unknown_key_is_refused(app: Application) -> laravel::Result<()> {
    product().await?;

    for path in ["activate", "check", "deactivate"] {
        app.post(format!("/api/v1/licenses/{path}"))
            .json(body("MELON-AAAAA-BBBBB-CCCCC-DDDDD", "example.com"))
            .await
            .assert_status(404)
            .assert_json(json!({
                "valid": false,
                "error": "invalid_key",
                "message": "This license key does not exist.",
            }));
    }

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_key_for_another_product_is_refused(app: Application) -> laravel::Result<()> {
    product().await?;
    let other = create!(Product::factory() { slug: "other-plugin" }).await?;
    let license = license_for(&other).await?;

    for path in ["activate", "check"] {
        app.post(format!("/api/v1/licenses/{path}"))
            .json(body(&license.key, "example.com"))
            .await
            .assert_status(403)
            .assert_json_path("error", "product_mismatch");
    }

    Ok(())
}

#[laravel::test(app = support::create)]
async fn expired_suspended_and_revoked_licenses_are_refused(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let expired = License::factory()
        .expired()
        .for_(License::product, &product)
        .create()
        .await?;
    let suspended = License::factory()
        .suspended()
        .for_(License::product, &product)
        .create()
        .await?;
    let revoked = License::factory()
        .revoked()
        .for_(License::product, &product)
        .create()
        .await?;

    for (license, code) in [(&expired, "expired"), (&suspended, "suspended"), (&revoked, "revoked")] {
        for path in ["activate", "check"] {
            app.post(format!("/api/v1/licenses/{path}"))
                .json(body(&license.key, "example.com"))
                .await
                .assert_status(403)
                .assert_json_path("valid", false)
                .assert_json_path("error", code);
        }
    }

    app.assert_database_count("activations", 0).await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_check_updates_the_last_checked_time(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = license_for(&product).await?;
    let activation = create!(Activation::factory() { license: &license, site_url: "example.com/blog" }).await?;
    assert!(activation.last_checked_at.is_none());

    app.post("/api/v1/licenses/check")
        .json(body(&license.key, "https://example.com/blog/"))
        .await
        .assert_ok()
        .assert_json_path("valid", true)
        .assert_json_path("activated", true)
        .assert_json_path("activations_used", 1);

    let activation = Activation::find_or_fail(activation.id).await?;
    assert!(activation.last_checked_at.is_some());

    Ok(())
}

#[laravel::test(app = support::create)]
async fn checking_a_site_that_is_not_activated_is_refused(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = license_for(&product).await?;

    app.post("/api/v1/licenses/check")
        .json(body(&license.key, "example.com"))
        .await
        .assert_status(404)
        .assert_json_path("error", "not_activated");

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_site_can_be_deactivated_to_free_its_slot(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = license_for(&product).await?;
    create!(Activation::factory() { license: &license, site_url: "example.com" }).await?;

    app.post("/api/v1/licenses/deactivate")
        .json(json!({ "license_key": license.key, "site_url": "https://www.example.com" }))
        .await
        .assert_ok()
        .assert_json_path("activated", false)
        .assert_json_path("activations_used", 0);

    app.post("/api/v1/licenses/activate")
        .json(body(&license.key, "another.example.com"))
        .await
        .assert_ok();

    app.post("/api/v1/licenses/deactivate")
        .json(json!({ "license_key": license.key, "site_url": "example.com" }))
        .await
        .assert_status(404)
        .assert_json_path("error", "not_activated");

    Ok(())
}

#[laravel::test(app = support::create)]
async fn missing_or_malformed_input_is_a_422(app: Application) {
    app.post("/api/v1/licenses/activate")
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_invalid(&["license_key", "product_slug", "site_url"]);

    app.post("/api/v1/licenses/check")
        .json(json!({ "license_key": "MELON-AAAAA-BBBBB-CCCCC-DDDDD", "product_slug": "demo-plugin", "site_url": "https:// /" }))
        .await
        .assert_status(422)
        .assert_invalid(&["site_url"]);

    app.post("/api/v1/licenses/deactivate")
        .json(json!({ "license_key": ["not", "a", "string"], "site_url": "example.com" }))
        .await
        .assert_status(422)
        .assert_invalid(&["license_key"]);
}

#[laravel::test(app = support::create)]
async fn responses_never_include_customer_details(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let customer = create!(Customer::factory() { name: "Secret Name", email: "secret@example.com" }).await?;
    let license = create!(License::factory() { product: &product, customer: &customer }).await?;

    let response = app
        .post("/api/v1/licenses/activate")
        .json(body(&license.key, "example.com"))
        .await;
    let text = response.text();

    assert!(!text.contains("Secret Name"));
    assert!(!text.contains("secret@example.com"));
    assert!(!text.contains("customer"));

    Ok(())
}

#[laravel::test(app = support::create)]
async fn the_api_is_rate_limited_per_ip(app: Application) {
    for _ in 0..60 {
        app.post("/api/v1/licenses/check")
            .json(body("MELON-AAAAA-BBBBB-CCCCC-DDDDD", "example.com"))
            .await
            .assert_status(404);
    }

    app.post("/api/v1/licenses/check")
        .json(body("MELON-AAAAA-BBBBB-CCCCC-DDDDD", "example.com"))
        .await
        .assert_status(429);

    app.post("/api/v1/licenses/check")
        .with_ip([203, 0, 113, 7])
        .json(body("MELON-AAAAA-BBBBB-CCCCC-DDDDD", "example.com"))
        .await
        .assert_status(404);

    app.travel(2.minutes());

    app.post("/api/v1/licenses/check")
        .json(body("MELON-AAAAA-BBBBB-CCCCC-DDDDD", "example.com"))
        .await
        .assert_status(404);
}

#[laravel::test(app = support::create)]
async fn the_api_needs_no_csrf_token_or_session(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = license_for(&product).await?;

    app.post("/api/v1/licenses/activate")
        .header("sec-fetch-site", "cross-site")
        .json(body(&license.key, "example.com"))
        .await
        .assert_ok()
        .assert_cookie_missing("laravel_session");

    Ok(())
}

#[laravel::test(app = support::create)]
async fn an_expired_license_can_still_be_deactivated(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let license = License::factory()
        .expired()
        .for_(License::product, &product)
        .create()
        .await?;
    create!(Activation::factory() { license: &license, site_url: "example.com" }).await?;

    app.post("/api/v1/licenses/deactivate")
        .json(json!({ "license_key": license.key, "site_url": "example.com" }))
        .await
        .assert_ok()
        .assert_json_path("valid", false)
        .assert_json_path("status", "expired")
        .assert_json_path("activated", false);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_429_carries_the_rate_limit_header(app: Application) {
    for _ in 0..60 {
        app.post("/api/v1/licenses/check")
            .json(body("MELON-AAAAA-BBBBB-CCCCC-DDDDD", "example.com"))
            .await;
    }

    app.post("/api/v1/licenses/check")
        .json(body("MELON-AAAAA-BBBBB-CCCCC-DDDDD", "example.com"))
        .await
        .assert_status(429)
        .assert_header("x-ratelimit-remaining", "0");
}
