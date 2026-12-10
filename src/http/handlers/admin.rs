use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{AdminPolicy, User};
use crate::modules;

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::view_dashboard, ()).await?;

    Ok(inertia::render(
        "admin/Dashboard",
        props! {
            userName => &user.name,
            menu => modules::admin_menu(),
        },
    ))
}
