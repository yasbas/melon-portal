use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_admin_dashboard_lists_the_menu_items_of_enabled_modules(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    let page = app.get("/admin").acting_as(&admin).await.assert_inertia();

    if cfg!(feature = "licensing") {
        page.equals("menu", json!([{ "label": "Licenses", "href": "/admin/licenses" }]));
    } else {
        page.equals("menu", json!([]));
    }

    Ok(())
}

#[cfg(feature = "licensing")]
#[laravel::test]
async fn guests_are_sent_from_module_pages_to_the_app_login(app: Application) {
    app.get("/admin/licenses").await.assert_redirect_to("/login");
    app.get("/admin/licenses/create").await.assert_redirect_to("/login");
}

#[cfg(not(feature = "licensing"))]
#[laravel::test]
async fn without_the_licensing_module_its_routes_and_tables_are_gone(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/admin/licenses").acting_as(&admin).await.assert_not_found();
    app.post("/api/v1/licenses/check")
        .json(json!({ "license_key": "MELON-AAAAA-BBBBB-CCCCC-DDDDD", "product_slug": "x", "site_url": "example.com" }))
        .await
        .assert_not_found();

    assert!(
        laravel::db::query!("SELECT COUNT(*) FROM licenses")
            .select()
            .await
            .is_err()
    );

    Ok(())
}
