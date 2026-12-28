mod common;

use common::{document, import};
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_held_month_can_be_published(app: Application) {
    import(&app, &document(), "").await;
    app.get("/en/2026-11").await.assert_not_found();
    app.command("month:publish 2026-11").await.assert_successful();
    app.get("/en/2026-11").await.assert_ok();
}

#[laravel::test]
async fn a_published_month_can_be_withdrawn(app: Application) {
    import(&app, &document(), "--publish").await;
    app.command("month:hold 2026-11").await.assert_successful();
    app.get("/en/2026-11").await.assert_not_found();
    app.get("/pictures/en/2026-11").await.assert_not_found();
}

#[laravel::test]
async fn one_language_can_be_published_alone(app: Application) {
    import(&app, &document(), "").await;
    let mut polish = document();
    polish["lang"] = json!("pl");
    import(&app, &polish, "").await;
    app.command("month:publish 2026-11 --lang pl").await.assert_successful();
    app.get("/pl/2026-11").await.assert_ok();
    app.get("/en/2026-11").await.assert_not_found();
}

#[laravel::test]
async fn a_month_that_was_never_imported_is_reported(app: Application) {
    app.command("month:publish 1999-01")
        .await
        .assert_failed()
        .assert_error_output_contains("No month 1999-01");
}
