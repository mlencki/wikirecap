use laravel::testing::prelude::*;

#[laravel::test]
async fn an_unknown_address_gets_the_page_of_errors(app: Application) {
    app.get("/en/2026-11/Cat")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("error.status", json!(404));
}

// A wrong method is answered before the page of errors can be used, so it gets the plain one.
#[laravel::test]
async fn errors_outside_the_pages_have_their_own_plain_page(app: Application) {
    app.post("/about")
        .await
        .assert_status(405)
        .assert_see("WikiRecap")
        .assert_see("405")
        .assert_see("This page can only be read")
        .assert_dont_see("Try again");
}

#[laravel::test]
async fn search_engines_are_asked_not_to_keep_pages_of_errors(app: Application) {
    app.get("/nowhere").await.assert_not_found().assert_see("noindex");
    app.get("/nowhere").await.assert_head().title("This page is not here · WikiRecap");
}
