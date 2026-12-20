//! GET /api/getupdate, kept only so old WCABE versions get a fast "no update".

mod support;

use laravel::testing::prelude::*;
use support::updates::{license, product, published_release};

#[laravel::test(app = support::create)]
async fn old_plugins_are_told_there_is_no_update(app: Application) -> laravel::Result<()> {
    let wcabe = product("wcabe").await?;
    published_release(&wcabe, "5.4.2").await?;
    license(&wcabe, "3b2eacab-db21-4840-86b1-f8f8ca50f929").await?;

    for path in [
        "/api/getupdate",
        "/api/getupdate?license_key=3b2eacab-db21-4840-86b1-f8f8ca50f929",
    ] {
        app.get(path)
            .header("user-agent", "WordPress/6.8; https://shop.example.com")
            .await
            .assert_ok()
            .assert_exact_json(json!({
                "name": "", "slug": "", "author": "", "author_profile": "",
                "version": "", "requires": "", "tested": "", "rating": 0, "num_ratings": 0,
                "requires_php": "", "last_updated": "",
                "sections": { "description": "", "installation": "", "changelog": "" },
                "banners": { "low": "", "high": "" },
                "download_url": "",
                "download_msg": "",
            }));
    }

    app.assert_database_empty("activations").await;

    Ok(())
}
