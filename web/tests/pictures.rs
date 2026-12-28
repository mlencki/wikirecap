mod common;

use app::pictures::{TitleWithViews, Words, draw, svg};
use common::{Views, app_at_its_address, document, import, most_read_with_a_story, views};
use laravel::testing::prelude::*;

/// Width and height from the header of a PNG file.
fn size(png: &[u8]) -> (u32, u32) {
    assert!(png.starts_with(b"\x89PNG"), "a PNG file");
    let number = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    (number(16), number(20))
}

#[laravel::test(app = app_at_its_address)]
async fn a_month_and_each_of_its_stories_have_a_picture_for_link_previews(app: Application) {
    import(&app, &document(), "--publish").await;
    for address in ["/pictures/en/2026-11", "/pictures/en/2026-11/Cat"] {
        let picture = app.get(address).await;
        picture.assert_ok().assert_header("content-type", "image/png");
        assert_eq!(size(picture.bytes()), (1200, 630));
    }
    app.get("/en/2026-11")
        .await
        .assert_head()
        .meta("og:image", "https://example.com/pictures/en/2026-11")
        .meta("og:image:width", "1200");
    app.get("/en/2026-11/Cat/Café")
        .await
        .assert_head()
        .meta("og:image", "https://example.com/pictures/en/2026-11/Cat");
}

#[laravel::test]
async fn a_most_read_month_has_pictures_of_itself_and_of_its_stories_with_pages(app: Application) {
    import(&app, &most_read_with_a_story(), "--publish").await;
    app.get("/pictures/en/2026-11").await.assert_ok().assert_header("content-type", "image/png");
    app.get("/pictures/en/2026-11/Dog").await.assert_not_found();
    let all = ["Cat".to_string(), "Café".to_string(), "Dog".to_string()];
    let story = words("November 2026", "Related articles on the English Wikipedia");
    let expected = draw(&story, &[read("Cat", 100), read("Café", 80)], &all).unwrap();
    let picture = app.get("/pictures/en/2026-11/Cat").await;
    assert!(picture.assert_ok().bytes()[..] == expected, "the picture of the story");
}

#[laravel::test]
async fn months_that_are_not_published_have_no_picture(app: Application) {
    import(&app, &document(), "").await;
    app.get("/pictures/en/2026-11").await.assert_not_found();
    app.get("/pictures/en/2026-11/Cat").await.assert_not_found();
}

fn words(when: &str, caption: &str) -> Words {
    Words { when: when.into(), caption: caption.into() }
}

fn read(title: &str, views: u64) -> TitleWithViews {
    TitleWithViews { title: title.into(), views }
}

#[laravel::test]
async fn each_picture_shows_the_titles_of_its_page(app: Application) {
    import(&app, &document(), "--publish").await;
    views(&app, "2026-11", "en", &[Views("Cat", &[60, 40], 5), Views("Dog", &[7], 5)]).await;
    let all = ["Cat".to_string(), "Café".to_string()];
    let of_year = ["Cat".to_string(), "Dog".to_string()];
    let month = words("November 2026", "What people read on the English Wikipedia");
    let story = words("November 2026", "Read together on the English Wikipedia");
    let year = words("2026", "The most read on the English Wikipedia");
    for (address, expected) in [
        ("/pictures/en/2026-11", draw(&month, &[read("Cat", 100)], &all).unwrap()),
        ("/pictures/en/2026-11/Cat", draw(&story, &[read("Cat", 100), read("Café", 80)], &all).unwrap()),
        ("/pictures/en/2026", draw(&year, &[read("Cat", 100), read("Dog", 7)], &of_year).unwrap()),
    ] {
        // The second time it can be the kept one.
        for time in ["first", "second"] {
            assert!(*app.get(address).await.bytes() == expected, "{address}, the {time} time");
        }
    }
}

fn app_with_its_cache_in_the_database() -> Application {
    app::testing::configure().with_envs([("CACHE_STORE", "database")]).create()
}

#[laravel::test(app = app_with_its_cache_in_the_database)]
async fn pictures_do_not_fill_the_database(app: Application) {
    import(&app, &document(), "--publish").await;
    for address in ["/pictures/en/2026-11", "/pictures/en/2026-11/Cat"] {
        app.get(address).await.assert_ok();
    }
    app.assert_database_empty("cache").await;
}

#[laravel::test]
async fn a_picture_may_be_kept_for_an_hour_but_is_gone_when_its_month_is_held(app: Application) {
    import(&app, &document(), "--publish").await;
    let addresses = ["/pictures/en/2026-11", "/pictures/en/2026-11/Cat"];
    for address in addresses {
        app.get(address).await.assert_ok().assert_header("cache-control", "public, max-age=3600");
    }
    app.command("month:hold 2026-11").await.assert_successful();
    for address in addresses {
        app.get(address).await.assert_not_found().assert_header_missing("cache-control");
    }
}

#[laravel::test]
async fn a_picture_follows_a_month_imported_again(app: Application) {
    import(&app, &document(), "--publish").await;
    let before = app.get("/pictures/en/2026-11").await.bytes().clone();
    let mut newer = document();
    newer["stories"][0]["members"][0]["title"] = json!("Dog");
    import(&app, &newer, "--publish").await;
    let after = app.get("/pictures/en/2026-11").await;
    assert!(*after.assert_ok().bytes() != before);
}

#[test]
fn titles_with_signs_of_markup_are_drawn_as_they_are() {
    let titles = [read("Cat & <Dog>", 10), read("\"Café\"", 5)];
    let words = words("November 2026", "Cat");
    let background = ["Zoo & co".to_string()];
    let text = svg(&words, &titles, &background);
    for written in ["Cat &amp; &lt;Dog&gt;", "&quot;Café&quot;", "Zoo &amp; co"] {
        assert!(text.contains(written), "{written} in {text}");
    }
    // Drawing stops on a picture that is not valid SVG.
    assert_eq!(size(&draw(&words, &titles, &background).unwrap()), (1200, 630));
}

#[test]
fn odd_titles_still_make_a_picture() {
    let long = "Cat ".repeat(100);
    for titles in [vec![], vec![read(&long, 5)], vec![read("Cat", 0)]] {
        assert_eq!(size(&draw(&words("2026", "Cat"), &titles, &[]).unwrap()), (1200, 630));
    }
}
