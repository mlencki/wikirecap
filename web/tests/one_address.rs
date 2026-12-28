//! Behind its proxy the site has one address, whatever name a request uses.

mod common;

use common::{app_at_its_address, document, import};
use laravel::testing::prelude::*;

/// The proxy in front of the site speaks HTTPS for it, and says so in a header.
#[laravel::test]
async fn behind_the_proxy_a_month_names_its_https_address(app: Application) {
    import(&app, &document(), "--publish").await;
    let address = app.get("/en/2026-11").header("x-forwarded-proto", "https").await;
    address.assert_head().link("canonical", "https://localhost:8300/en/2026-11");
}

/// The name with `www.` reaches the same server. It must not become a second address of every page.
#[laravel::test(app = app_at_its_address)]
async fn the_name_with_www_sends_to_the_one_address(app: Application) {
    for page in ["/", "/?from=a/b", "/en/2026-11?from=link"] {
        app.get(page)
            .header("host", "www.example.com")
            .await
            .assert_status(301)
            .assert_header("location", &format!("https://example.com{page}"));
    }
    app.get("/about").header("host", "example.com").await.assert_ok();
}
