use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{account, admin, admin_licenses, sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/admin", admin::show);
        route.get("/admin/licenses", admin_licenses::index);
        route.get("/admin/licenses/create", admin_licenses::create);
        route.post("/admin/licenses", admin_licenses::store);
        route.get("/account", account::show);
    });

    route.fallback(async || laravel::abort(404));
}
