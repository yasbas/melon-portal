mod support;

use laravel::model::update;
use laravel::testing::prelude::*;
use melon_licensing::models::{License, LicenseStatus};

#[laravel::test(app = support::create)]
async fn an_active_license_that_has_not_expired_is_valid(_app: Application) -> laravel::Result<()> {
    let license = License::factory().create().await?;

    assert_eq!(license.status, LicenseStatus::Active);
    assert!(license.expires_at.is_some());
    assert!(license.is_valid());

    Ok(())
}

#[laravel::test(app = support::create)]
async fn an_active_lifetime_license_is_valid(_app: Application) -> laravel::Result<()> {
    let license = License::factory().lifetime().create().await?;

    assert!(license.expires_at.is_none());
    assert!(license.is_valid());

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_license_past_its_expiry_date_is_not_valid(_app: Application) -> laravel::Result<()> {
    let license = License::factory().expired().create().await?;

    assert_eq!(license.status, LicenseStatus::Active);
    assert!(!license.is_valid());

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_license_becomes_invalid_once_its_expiry_date_passes(app: Application) -> laravel::Result<()> {
    let license = License::factory().create().await?;

    app.travel(366.days());

    assert!(!license.is_valid());

    Ok(())
}

#[laravel::test(app = support::create)]
async fn suspended_and_revoked_licenses_are_not_valid(_app: Application) -> laravel::Result<()> {
    let suspended = License::factory().lifetime().suspended().create().await?;
    let revoked = License::factory().lifetime().revoked().create().await?;

    assert!(!suspended.is_valid());
    assert!(!revoked.is_valid());

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_license_with_the_expired_status_is_not_valid(_app: Application) -> laravel::Result<()> {
    let mut license = License::factory().lifetime().create().await?;

    update!(license {
        status: LicenseStatus::Expired
    })
    .await?;

    assert!(!license.is_valid());
    assert_eq!(License::find_or_fail(license.id).await?.status, LicenseStatus::Expired);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn the_effective_status_is_expired_once_the_expiry_date_passes(app: Application) -> laravel::Result<()> {
    let active = License::factory().create().await?;
    let past_date = License::factory().expired().create().await?;
    let suspended_past_date = License::factory().expired().suspended().create().await?;
    let suspended = License::factory().lifetime().suspended().create().await?;

    assert_eq!(active.effective_status(), LicenseStatus::Active);
    assert_eq!(past_date.status, LicenseStatus::Active);
    assert_eq!(past_date.effective_status(), LicenseStatus::Expired);
    assert_eq!(suspended_past_date.effective_status(), LicenseStatus::Expired);
    assert_eq!(suspended.effective_status(), LicenseStatus::Suspended);

    app.travel(366.days());
    assert_eq!(active.effective_status(), LicenseStatus::Expired);

    Ok(())
}
