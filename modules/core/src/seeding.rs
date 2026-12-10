/// Demo seeders create logins with known passwords, so they stop when APP_ENV is production.
pub fn refuse_in_production() -> laravel::Result<()> {
    if laravel::config().app.env.is_production() {
        return Err(laravel::Error::msg(
            "The demo seeders create logins with known passwords and refuse to run in production.",
        ));
    }

    Ok(())
}
