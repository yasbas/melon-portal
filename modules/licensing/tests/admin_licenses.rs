mod support;

use laravel::testing::prelude::*;
use melon_core::models::{Customer, Product, User};
use melon_licensing::models::{License, LicenseStatus};
use melon_licensing::seeder;

#[laravel::test(app = support::create)]
async fn admins_see_the_licenses_newest_first(app: Application) -> laravel::Result<()> {
    app.seed(seeder::licensing).await;
    let admin = User::factory().admin().create().await?;
    let newest = License::query()
        .order_by(License::id.desc())
        .first()
        .await?
        .expect("the seeder created licenses");

    app.get("/admin/licenses")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("licensing/admin/licenses/Index")
        .has_count("licenses.data", 3)
        .equals("licenses.total", 3)
        .first("licenses.data", |row| {
            row.equals("id", newest.id)
                .equals("key", newest.key.as_str())
                .equals("customer", "Demo Customer")
                .equals("product", "Demo Plugin")
                .equals("status", "suspended")
                .equals("siteLimit", 1)
                .has("expiresOn")
        })
        .contains(
            "licenses.data",
            json!({
                "id": newest.id - 2,
                "key": License::find_or_fail(newest.id - 2).await?.key,
                "customer": "Demo Customer",
                "product": "Demo Plugin",
                "status": "active",
                "expiresOn": null,
                "siteLimit": 1,
            }),
        );

    Ok(())
}

#[laravel::test(app = support::create)]
async fn the_list_is_paginated(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    License::factory().count(30).create().await?;

    app.get("/admin/licenses?page=2")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("licenses.data", 5)
        .equals("licenses.current_page", 2);

    Ok(())
}

#[laravel::test(app = support::create)]
async fn the_form_lists_customers_and_products(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let customer = Customer::factory().create().await?;
    let product = Product::factory().create().await?;

    app.get("/admin/licenses/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("licensing/admin/licenses/Create")
        .contains(
            "customers",
            json!({ "id": customer.id, "label": format!("{} <{}>", customer.name, customer.email) }),
        )
        .contains("products", json!({ "id": product.id, "label": product.name }));

    Ok(())
}

// The redirect to /login is checked in the app's tests: only the app can mark its login page...
#[laravel::test(app = support::create)]
async fn guests_are_refused(app: Application) {
    app.get("/admin/licenses").await.assert_unauthorized();
    app.get("/admin/licenses/create").await.assert_unauthorized();
}

#[laravel::test(app = support::create)]
async fn customers_get_a_403(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let owner = Customer::factory().create().await?;
    let product = Product::factory().create().await?;

    app.get("/admin/licenses").acting_as(&customer).await.assert_forbidden();
    app.get("/admin/licenses/create")
        .acting_as(&customer)
        .await
        .assert_forbidden();

    app.post("/admin/licenses")
        .acting_as(&customer)
        .form(valid_form(&owner, &product))
        .await
        .assert_forbidden();

    app.assert_database_count("licenses", 0).await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn admins_can_create_a_license(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let customer = Customer::factory().create().await?;
    let product = Product::factory().create().await?;

    let mut form = valid_form(&customer, &product);
    form[2] = ("status", "suspended".into());
    form[3] = ("expires_on", "2030-06-30".into());
    form[4] = ("site_limit", "3".into());

    let response = app.post("/admin/licenses").acting_as(&admin).form(form).await;

    response.assert_redirect_to("/admin/licenses");

    let license = License::query()
        .filter(License::customer_id.eq(customer.id))
        .first()
        .await?
        .expect("the license was created");

    assert!(license.key.starts_with("MELON-"));
    assert_eq!(license.product_id, product.id);
    assert_eq!(license.status, LicenseStatus::Suspended);
    assert_eq!(license.site_limit, 3);
    assert_eq!(
        license.expires_at.map(|expires_at| expires_at.to_string()),
        Some("2030-06-30T23:59:59.999999Z".to_string())
    );

    app.get("/admin/licenses")
        .acting_as(&admin)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash("createdKey", license.key.as_str());

    Ok(())
}

#[laravel::test(app = support::create)]
async fn an_empty_expiry_date_creates_a_lifetime_license(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let customer = Customer::factory().create().await?;
    let product = Product::factory().create().await?;

    app.post("/admin/licenses")
        .acting_as(&admin)
        .form(valid_form(&customer, &product))
        .await
        .assert_redirect_to("/admin/licenses");

    let license = License::query().first().await?.expect("the license was created");

    assert!(license.expires_at.is_none());
    assert!(license.is_valid());

    Ok(())
}

#[laravel::test(app = support::create)]
async fn invalid_input_goes_back_with_errors_and_old_input(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/admin/licenses")
        .acting_as(&admin)
        .from("/admin/licenses/create")
        .form([
            ("customer_id", ""),
            ("product_id", "999999"),
            ("status", "active"),
            ("expires_on", "2020-01-01"),
            ("site_limit", "0"),
        ])
        .await
        .assert_redirect_back_with_errors(&["customer_id", "product_id", "expires_on", "site_limit"])
        .assert_invalid_messages(&[
            ("customer_id", "The customer field is required."),
            ("product_id", "The selected product is invalid."),
            ("site_limit", "The site limit field must be at least 1."),
        ])
        .assert_valid(&["status"])
        .assert_session_has_input("product_id", "999999")
        .assert_session_has_input("site_limit", "0");

    app.assert_database_count("licenses", 0).await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_malformed_date_or_unknown_status_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let customer = Customer::factory().create().await?;
    let product = Product::factory().create().await?;

    let mut form = valid_form(&customer, &product);
    form[2] = ("status", "deleted".into());
    form[3] = ("expires_on", "31/12/2030".into());

    app.post("/admin/licenses")
        .acting_as(&admin)
        .from("/admin/licenses/create")
        .form(form)
        .await
        .assert_redirect_back_with_errors(&["status", "expires_on"]);

    app.assert_database_count("licenses", 0).await;

    Ok(())
}

#[laravel::test(app = support::create)]
async fn a_cross_site_post_is_rejected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let customer = Customer::factory().create().await?;
    let product = Product::factory().create().await?;

    app.post("/admin/licenses")
        .acting_as(&admin)
        .header("sec-fetch-site", "cross-site")
        .form(valid_form(&customer, &product))
        .await
        .assert_forbidden()
        .assert_header("x-csrf-error", "token-mismatch");

    app.assert_database_count("licenses", 0).await;

    Ok(())
}

fn valid_form(customer: &Customer, product: &Product) -> [(&'static str, String); 5] {
    [
        ("customer_id", customer.id.to_string()),
        ("product_id", product.id.to_string()),
        ("status", "active".into()),
        ("expires_on", String::new()),
        ("site_limit", "1".into()),
    ]
}

#[laravel::test(app = support::create)]
async fn a_license_past_its_expiry_date_is_listed_as_expired(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let license = License::factory().expired().create().await?;

    app.get("/admin/licenses")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .first("licenses.data", |row| {
            row.equals("id", license.id).equals("status", "expired").etc()
        });

    Ok(())
}
