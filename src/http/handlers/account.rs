use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::admin;
use crate::models::User;

// Admins have their own area, so the customer account page sends them there...
#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> Response {
    if user.is_admin() {
        return redirect!(admin::show).into_response();
    }

    inertia::render("account/Show", props! { userName => &user.name }).into_response()
}
