//! GET /downloadupdate/{slug}, where WordPress fetches the zip.

mod support;

use laravel::model::{create, update};
use laravel::testing::prelude::*;
use melon_licensing::models::{Activation, DownloadUrl, LicenseStatus, Release, SiteStatus};
use support::updates::{ZIP, getupdate, license, path_of, product, published_release};

const ENVATO_CODE: &str = "3b2eacab-db21-4840-86b1-f8f8ca50f929";
const SITE: &str = "https://shop.example.com";
const LINK_NO_LONGER_VALID: &str = "Access denied - download link expired or no longer valid. Check for updates again.";

/// Asks for an update the way a plugin does and returns the path of the download URL it got.
async fn download_path(app: &Application, key: &str, site: &str, plugin: &str) -> String {
    let response = app.get(getupdate(key, site, plugin)).await;
    let url = response.json()["download_url"].as_str().unwrap_or_default().to_owned();

    assert!(!url.is_empty(), "no download URL: {}", response.text());

    path_of(&url)
}

#[laravel::test(app = support::create)]
async fn the_url_from_an_update_check_downloads_the_release(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    let release = published_release(&wcabe, "5.4.2").await?;
    license(&wcabe, ENVATO_CODE).await?;

    let path = download_path(&app, ENVATO_CODE, SITE, "wcabe").await;
    let response = app.get(&path).await;

    response.assert_ok().assert_download("wcabe.zip");
    assert_eq!(response.bytes().as_ref(), ZIP);

    assert_eq!(Release::find_or_fail(release.id).await?.downloads, 1);
    app.assert_database_has("download_urls", json!({ "total_hits": 1 }))
        .await;
    app.assert_database_has("download_site_hits", json!({ "daily_hits": 1 }))
        .await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn one_license_keeps_one_slug_per_plugin(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    license(&wcabe, ENVATO_CODE).await?;

    let first = download_path(&app, ENVATO_CODE, SITE, "wcabe").await;
    let second = download_path(&app, ENVATO_CODE, "https://other.example.com", "wcabe").await;

    let slug = |path: &str| path.split('?').next().unwrap_or_default().to_owned();
    assert_eq!(slug(&first), slug(&second));
    app.assert_database_count("download_urls", 1).await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn an_unknown_slug_is_not_found(app: Application) -> laravel::Result<()> {
    app.get("/downloadupdate/nothere1?expires=4102444800&signature=00")
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_tampered_unsigned_or_expired_url_is_refused(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    license(&wcabe, ENVATO_CODE).await?;

    let path = download_path(&app, ENVATO_CODE, SITE, "wcabe").await;
    let (without_signature, _) = path.split_once("&signature=").expect("the URL is signed");

    for refused in [
        without_signature.to_owned(),
        path.replacen("&site=", "&site=9", 1),
        format!("{}0", &path[..path.len() - 1]),
    ] {
        app.get(&refused)
            .await
            .assert_forbidden()
            .assert_see(LINK_NO_LONGER_VALID);
    }

    app.travel(49.hours());
    app.get(&path).await.assert_forbidden();

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_url_signed_by_the_old_license_manager_still_works(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    let license = license(&wcabe, ENVATO_CODE).await?;
    create!(DownloadUrl {
        slug: "abcd1234",
        license: &license,
        product: &wcabe
    })
    .await?;

    // HMAC-SHA256 of "/downloadupdate/abcd1234?expires=4102444800" with the app key, as Laravel PHP signs...
    app.get("/downloadupdate/abcd1234?expires=4102444800&signature=be891797c52fddc1983de5a2a5cf7a7a566297728c37985df7e4cf1efe641adc")
        .await
        .assert_ok()
        .assert_download("wcabe.zip");

    Ok(())
}

#[laravel::test(app = support::create)]
async fn banning_suspending_or_expiring_a_license_stops_its_urls(app: Application) -> laravel::Result<()> {
    let g2 = product("wcabe-g2-pro").await?;
    published_release(&g2, "2.0.0").await?;
    let mut license = license(&g2, "wcabe-g2-pro-pc-abc123").await?;

    let path = download_path(&app, "wcabe-g2-pro-pc-abc123", SITE, "wcabe-g2-pro").await;

    let cases = [
        (LicenseStatus::Revoked, None, "Access denied - license banned"),
        (
            LicenseStatus::Suspended,
            None,
            "Access denied - license suspended (refund/chargeback)",
        ),
        (
            LicenseStatus::Active,
            Some(laravel::now().minus(2.days()).timestamp()),
            "Access denied - license expired. Renew to get updates and support.",
        ),
    ];

    for (status, expires_at, message) in cases {
        update!(license {
            status: status,
            expires_at: expires_at
        })
        .await?;

        app.get(&path).await.assert_forbidden().assert_see(message);
    }

    Ok(())
}

#[laravel::test(app = support::create)]
async fn rejecting_the_site_stops_its_url(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    let license = license(&wcabe, ENVATO_CODE).await?;

    let path = download_path(&app, ENVATO_CODE, SITE, "wcabe").await;

    update!(Activation::query().filter(Activation::license_id.eq(license.id)) { status: SiteStatus::Rejected }).await?;

    app.get(&path).await.assert_forbidden().assert_see(LINK_NO_LONGER_VALID);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_pulled_release_is_not_found_and_costs_no_download(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    let mut release = published_release(&wcabe, "5.4.2").await?;
    license(&wcabe, ENVATO_CODE).await?;

    let path = download_path(&app, ENVATO_CODE, SITE, "wcabe").await;
    update!(release { published: false }).await?;

    app.get(&path).await.assert_not_found();
    app.assert_database_empty("download_site_hits").await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn each_site_may_download_five_times_a_day(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    license(&wcabe, ENVATO_CODE).await?;

    let path = download_path(&app, ENVATO_CODE, SITE, "wcabe").await;

    for _ in 0..5 {
        app.get(&path).await.assert_ok();
    }

    app.get(&path)
        .await
        .assert_status(503)
        .assert_see("Service temporarily unavailable");

    let other_site = download_path(&app, ENVATO_CODE, "https://other.example.com", "wcabe").await;
    app.get(&other_site).await.assert_ok();

    app.travel(1.day());
    app.get(&path).await.assert_ok();

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_local_install_shares_the_urls_own_daily_limit(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    license(&wcabe, ENVATO_CODE).await?;

    let path = download_path(&app, ENVATO_CODE, "http://localhost", "wcabe").await;
    assert!(!path.contains("site="), "{path}");

    for _ in 0..5 {
        app.get(&path).await.assert_ok();
    }

    app.get(&path).await.assert_status(503);
    app.assert_database_has("download_urls", json!({ "daily_hits": 5, "total_hits": 5 }))
        .await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn removing_an_add_on_stops_its_url(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    let paste = product("paste-from-excel").await?;
    published_release(&paste, "1.2.0").await?;
    let license = license(&wcabe, ENVATO_CODE).await?;
    license.add_product(paste.id).await?;

    let path = download_path(&app, ENVATO_CODE, SITE, "paste-from-excel").await;
    app.get(&path).await.assert_ok().assert_download("paste-from-excel.zip");

    laravel::db::table("license_products").delete().await?;

    app.get(&path)
        .await
        .assert_forbidden()
        .assert_see("Access denied - plugin not enabled for this license");

    Ok(())
}
