//! GET /api/v1/getupdate answers exactly as the old License Manager did.

mod support;

use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use melon_core::models::Product;
use melon_licensing::models::{Activation, License, SiteStatus};
use melon_licensing::updates;
use support::updates::{getupdate, license, product, published_release};

const ENVATO_CODE: &str = "3b2eacab-db21-4840-86b1-f8f8ca50f929";
const G2_CODE: &str = "wcabe-g2-pro-pc-abc123";

fn no_update(download_msg: &str) -> serde_json::Value {
    json!({
        "name": "", "slug": "", "author": "", "author_profile": "",
        "version": "", "requires": "", "tested": "", "rating": 0, "num_ratings": 0,
        "requires_php": "", "last_updated": "",
        "sections": { "description": "", "installation": "", "changelog": "" },
        "banners": { "low": "", "high": "" },
        "download_url": "",
        "download_msg": download_msg,
    })
}

#[laravel::test(app = support::create)]
async fn without_a_license_it_answers_no_update_with_every_key(app: Application) -> laravel::Result<()> {
    product("wcabe").await?;

    app.get("/api/v1/getupdate")
        .await
        .assert_ok()
        .assert_exact_json(no_update(updates::NO_PURCHASE_CODE));

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_valid_license_gets_the_release_and_a_signed_download_url(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    let release = published_release(&wcabe, "5.4.2").await?;
    let license = license(&wcabe, ENVATO_CODE).await?;

    let response = app
        .get(getupdate(ENVATO_CODE, "https://www.shop.example.com/", "wcabe"))
        .await;

    response.assert_ok().assert_json(json!({
        "name": release.name,
        "slug": release.slug,
        "version": "5.4.2",
        "rating": "100",
        "num_ratings": 10,
        "sections": { "changelog": "Changelog" },
        "download_msg": "",
    }));

    let activation = Activation::first_where(Activation::license_id.eq(license.id))
        .await?
        .expect("the site was activated by its first update check");
    assert_eq!(activation.site_url, "shop.example.com");
    assert_eq!(activation.status, SiteStatus::Approved);
    assert_eq!(activation.total_requests, 1);

    let url = response.json()["download_url"].as_str().unwrap_or_default().to_owned();
    let prefix = format!("{}/downloadupdate/", support::APP_URL);
    assert!(url.starts_with(&prefix), "{url}");
    assert!(url.contains(&format!("&site={}&signature=", activation.id)), "{url}");

    Ok(())
}

#[laravel::test(app = support::create)]
async fn the_plugin_defaults_to_wcabe(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    license(&wcabe, ENVATO_CODE).await?;

    let path = getupdate(ENVATO_CODE, "https://shop.example.com", "").replace("&plugin_slug=", "");

    app.get(&path)
        .await
        .assert_ok()
        .assert_json_path("version", "5.4.2")
        .assert_json_path_where("download_url", |url: String| !url.is_empty());

    Ok(())
}

#[laravel::test(app = support::create)]
async fn an_unknown_or_inactive_plugin_gets_only_a_message(app: Application) -> laravel::Result<()> {
    create!(Product::factory().inactive() { slug: "old-plugin" }).await?;

    for slug in ["missing-plugin", "old-plugin"] {
        app.get(getupdate(ENVATO_CODE, "https://shop.example.com", slug))
            .await
            .assert_ok()
            .assert_exact_json(json!({ "download_url": "", "download_msg": "Plugin not found or not active." }));
    }

    Ok(())
}

#[laravel::test(app = support::create)]
async fn the_key_is_matched_without_regard_to_case(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    license(&wcabe, ENVATO_CODE).await?;

    app.get(getupdate(
        &ENVATO_CODE.to_uppercase(),
        "https://shop.example.com",
        "wcabe",
    ))
    .await
    .assert_json_path("download_msg", "")
    .assert_json_path_where("download_url", |url: String| !url.is_empty());

    Ok(())
}

#[laravel::test(app = support::create)]
async fn banned_and_suspended_licenses_get_their_message_and_no_url(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    create!(License::factory().revoked() { product: &wcabe, key: "wcabe-pc-banned" }).await?;
    create!(License::factory().suspended() { product: &wcabe, key: "wcabe-pc-refunded" }).await?;

    for (key, message) in [
        ("wcabe-pc-banned", updates::BANNED),
        ("wcabe-pc-refunded", updates::SUSPENDED),
    ] {
        app.get(getupdate(key, "https://shop.example.com", "wcabe"))
            .await
            .assert_ok()
            .assert_json(json!({ "version": "5.4.2", "download_url": "", "download_msg": message }));
    }

    app.assert_database_empty("activations").await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_license_updates_only_its_own_plugin_and_its_add_ons(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    let paste = product("paste-from-excel").await?;
    let g2 = product("wcabe-g2-pro").await?;
    published_release(&paste, "1.2.0").await?;
    let license = license(&wcabe, ENVATO_CODE).await?;
    license.add_product(paste.id).await?;

    app.get(getupdate(ENVATO_CODE, "https://shop.example.com", "paste-from-excel"))
        .await
        .assert_json_path("version", "1.2.0")
        .assert_json_path_where("download_url", |url: String| !url.is_empty());

    app.get(getupdate(ENVATO_CODE, "https://shop.example.com", &g2.slug))
        .await
        .assert_json_path("download_msg", updates::NOT_ENTITLED);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_site_past_the_limit_waits_for_approval(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    let license = create!(License::factory() { product: &wcabe, key: ENVATO_CODE, site_limit: 1 }).await?;

    app.get(getupdate(ENVATO_CODE, "https://first.com", "wcabe"))
        .await
        .assert_json_path("download_msg", "");

    app.get(getupdate(ENVATO_CODE, "https://second.com", "wcabe"))
        .await
        .assert_json(json!({ "download_url": "", "download_msg": updates::SITE_LIMIT_REACHED }));

    app.get(getupdate(ENVATO_CODE, "https://second.com", "wcabe"))
        .await
        .assert_json(json!({ "download_url": "", "download_msg": updates::SITE_PENDING }));

    app.assert_database_has(
        "activations",
        json!({ "license_id": license.id, "site_url": "second.com", "status": "pending" }),
    )
    .await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_rejected_site_is_told_so(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    let license = license(&wcabe, ENVATO_CODE).await?;
    create!(Activation::factory().rejected() { license: &license, site_url: "shop.example.com" }).await?;

    app.get(getupdate(ENVATO_CODE, "https://shop.example.com", "wcabe"))
        .await
        .assert_json(json!({ "download_url": "", "download_msg": updates::SITE_REJECTED }));

    Ok(())
}

#[laravel::test(app = support::create)]
async fn staging_copies_have_their_own_free_pool(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    create!(License::factory() { product: &wcabe, key: ENVATO_CODE, site_limit: 1 }).await?;

    for site in [
        "https://shop.com",
        "https://staging.shop.com",
        "https://shop.wpengine.com",
        "https://dev2.shop.com",
    ] {
        app.get(getupdate(ENVATO_CODE, site, "wcabe"))
            .await
            .assert_json_path("download_msg", "");
    }

    app.get(getupdate(ENVATO_CODE, "https://qa.shop.com", "wcabe"))
        .await
        .assert_json_path("download_msg", updates::SITE_LIMIT_REACHED);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_local_install_is_free_and_not_stored(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    create!(License::factory() { product: &wcabe, key: ENVATO_CODE, site_limit: 0 }).await?;

    for site in [
        "http://localhost:8080",
        "https://shop.test",
        "http://192.168.1.5/wp",
        "",
    ] {
        let response = app.get(getupdate(ENVATO_CODE, site, "wcabe")).await;

        response.assert_json_path("download_msg", "");

        let url = response.json()["download_url"].as_str().unwrap_or_default().to_owned();
        assert!(!url.is_empty() && !url.contains("site="), "{site}: {url}");
    }

    app.assert_database_empty("activations").await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn an_expired_wpmelon_license_gets_no_url_but_its_site_is_tracked(app: Application) -> laravel::Result<()> {
    let g2 = product("wcabe-g2-pro").await?;
    published_release(&g2, "2.0.0").await?;
    let license = create!(License::factory().expired() { product: &g2, key: G2_CODE }).await?;

    app.get(getupdate(G2_CODE, "https://shop.example.com", "wcabe-g2-pro"))
        .await
        .assert_json(json!({ "version": "2.0.0", "download_url": "", "download_msg": updates::EXPIRED }));

    app.assert_database_has(
        "activations",
        json!({ "license_id": license.id, "site_url": "shop.example.com" }),
    )
    .await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn the_expiry_day_itself_still_gets_updates(app: Application) -> laravel::Result<()> {
    let g2 = product("wcabe-g2-pro").await?;
    published_release(&g2, "2.0.0").await?;
    let expires_at: Timestamp = "2026-12-19T01:00:00Z".parse()?;
    app.travel_to("2026-12-19T23:00:00Z".parse::<Timestamp>()?);
    create!(License::factory() { product: &g2, key: G2_CODE, expires_at: expires_at }).await?;

    app.get(getupdate(G2_CODE, "https://shop.example.com", "wcabe-g2-pro"))
        .await
        .assert_json_path("download_msg", "");

    Ok(())
}

#[laravel::test(app = support::create)]
async fn codecanyon_and_old_wcabe_licenses_keep_updates_after_support_ends(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;

    for key in [ENVATO_CODE, "wcabe-pc-abc123"] {
        create!(License::factory().expired() { product: &wcabe, key: key }).await?;

        app.get(getupdate(key, "https://shop.example.com", "wcabe"))
            .await
            .assert_json_path("download_msg", "")
            .assert_json_path_where("download_url", |url: String| !url.is_empty());
    }

    Ok(())
}

#[laravel::test(app = support::create)]
async fn without_a_release_the_license_state_is_still_reported(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    let license = license(&wcabe, ENVATO_CODE).await?;
    create!(License::factory().revoked() { product: &wcabe, key: "wcabe-pc-banned" }).await?;

    app.get(getupdate(ENVATO_CODE, "https://shop.example.com", "wcabe"))
        .await
        .assert_exact_json(no_update(""));

    app.get(getupdate("wcabe-pc-banned", "https://shop.example.com", "wcabe"))
        .await
        .assert_exact_json(no_update(updates::BANNED));

    app.assert_database_has("activations", json!({ "license_id": license.id }))
        .await;
    app.assert_database_empty("download_urls").await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn unknown_keys_get_the_old_texts(app: Application) -> laravel::Result<()> {
    product("wcabe").await?;

    let cases = [
        ("wcabe-pc-doesnotexist", updates::KEY_NOT_FOUND.to_owned()),
        ("MELON-AAAAA-BBBBB-CCCCC-DDDDD", updates::KEY_NOT_FOUND.to_owned()),
        ("abc", "Invalid license code: code is too short (3 chars).".to_owned()),
        (
            "not a code at all",
            "Invalid license code: contains invalid characters.".to_owned(),
        ),
        (
            "abcdefghijklmnop",
            "Invalid license code: format is incorrect.".to_owned(),
        ),
        (ENVATO_CODE, updates::SERVER_ERROR.to_owned()),
    ];

    for (key, message) in cases {
        app.get(getupdate(key, "https://shop.example.com", "wcabe"))
            .await
            .assert_ok()
            .assert_exact_json(no_update(&message));
    }

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_known_site_counts_one_request_an_hour(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    license(&wcabe, ENVATO_CODE).await?;

    for _ in 0..3 {
        app.get(getupdate(ENVATO_CODE, "https://shop.example.com", "wcabe"))
            .await
            .assert_ok();
    }

    app.travel(61.minutes());
    app.get(getupdate(ENVATO_CODE, "https://shop.example.com", "wcabe"))
        .await
        .assert_ok();

    app.assert_database_has(
        "activations",
        json!({ "site_url": "shop.example.com", "total_requests": 2 }),
    )
    .await;
    app.assert_database_count("activations", 1).await;

    Ok(())
}

#[test]
fn the_license_parameter_is_decoded_leniently() {
    use melon_licensing::http::plugin_updates::license_parts;

    let cases = [
        ("", ("", "")),
        ("!!!", ("", "")),
        (
            &support::updates::license_param(" code \t", " https://shop.example.com "),
            ("code", "https://shop.example.com"),
        ),
        (&support::updates::license_param("code", ""), ("code", "")),
        (
            &support::updates::license_param("code-only-no-pipe", ""),
            ("code-only-no-pipe", ""),
        ),
    ];

    for (license, (key, site)) in cases {
        assert_eq!(license_parts(license), (key.to_owned(), site.to_owned()), "{license:?}");
    }
}
