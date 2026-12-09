use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders_for_guests(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
}

#[laravel::test]
async fn logged_in_users_are_sent_away_from_the_login_page(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;

    app.get("/login")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account");

    app.get("/login")
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Dashboard");

    Ok(())
}

#[laravel::test]
async fn admins_land_on_the_admin_area(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    let response = app
        .post("/login")
        .form([("email", admin.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/admin").assert_authenticated_as(&admin);

    app.get("/admin")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Dashboard")
        .equals("userName", admin.name.as_str());

    Ok(())
}

#[laravel::test]
async fn customers_land_on_their_account(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    let response = app
        .post("/login")
        .form([("email", customer.email.as_str()), ("password", "password")])
        .await;

    response
        .assert_redirect_to("/account")
        .assert_authenticated_as(&customer);

    app.get("/account")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("account/Show")
        .equals("userName", customer.name.as_str());

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_shows_an_error_and_logs_nobody_in(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", customer.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "These credentials do not match our records.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_is_throttled_after_five_failed_attempts(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", customer.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_guest();
    }

    app.post("/login")
        .form([("email", customer.email.as_str()), ("password", "password")])
        .await
        .assert_status(429)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}
