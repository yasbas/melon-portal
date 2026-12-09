use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/admin").await.assert_redirect_to("/login");
    app.get("/account").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn customers_cannot_open_the_admin_area(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    app.get("/admin").acting_as(&customer).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_are_sent_from_the_account_page_to_the_admin_area(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/account").acting_as(&admin).await.assert_redirect_to("/admin");

    Ok(())
}
