use app::models::{Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_creates_an_admin_who_can_log_in(app: Application) -> laravel::Result<()> {
    app.command("user:create-admin --name Yas --email Admin@Example.com")
        .expects_password("Choose a password", "secret-password")
        .await
        .assert_successful();

    let admin = User::first_where(User::email.eq("admin@example.com"))
        .await?
        .expect("the admin was created");

    assert_eq!(admin.role, Role::Admin);
    assert_eq!(admin.name, "Yas");

    app.post("/login")
        .form([("email", "admin@example.com"), ("password", "secret-password")])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test]
async fn it_asks_for_the_name_and_email_when_they_are_missing(app: Application) -> laravel::Result<()> {
    app.command("user:create-admin")
        .expects_question("What is the admin's name?", "Yas")
        .expects_question("What is their email address?", "admin@example.com")
        .expects_password("Choose a password", "secret-password")
        .await
        .assert_successful();

    app.assert_database_has("users", json!({ "email": "admin@example.com", "role": "admin" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn it_refuses_an_email_that_is_already_taken(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.command("user:create-admin --name Yas --email taken@example.com")
        .await
        .assert_failed()
        .assert_error_output_contains("already exists");

    app.assert_database_count("users", 1).await;

    Ok(())
}
