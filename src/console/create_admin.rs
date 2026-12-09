use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::{Role, User};

/// Create an admin user who can log in at /login.
#[command("user:create-admin")]
async fn create_admin(
    /// The admin's name.
    #[arg(long)]
    name: Option<String>,
    /// The admin's email address.
    #[arg(long)]
    email: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let name = match name {
        Some(name) => name,
        None => console.ask("What is the admin's name?").required(true).await?,
    };

    let email = match email {
        Some(email) => email,
        None => console.ask("What is their email address?").required(true).await?,
    }
    .to_lowercase();

    if !email.contains('@') {
        console.error(format!("`{email}` is not an email address."));

        return Ok(1);
    }

    if User::first_where(User::email.eq(&email)).await?.is_some() {
        console.error(format!("A user with the email `{email}` already exists."));

        return Ok(1);
    }

    let password = console
        .password("Choose a password")
        .required(true)
        .validate(|password: &String| {
            if password.len() >= 8 {
                Ok(())
            } else {
                Err("Use at least eight characters.")
            }
        })
        .await?;

    create!(User {
        name: &name,
        email: &email,
        password: &password,
        role: Role::Admin,
        email_verified_at: laravel::now(),
    })
    .await?;

    console.success(format!("Admin `{email}` created."));

    Ok(0)
}
