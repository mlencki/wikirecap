//! What the headers of an answer tell a browser: what it may keep, and what a page may load.

mod common;

use base64::prelude::{BASE64_STANDARD, Engine};
use common::{document, import};
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};

/// A built script that exists only while the test runs, with a name of its own, so that neither another test nor a
/// build of the scripts meets it. The files are served from this folder, so it cannot be a temporary one elsewhere.
fn built_script(content: &str) -> tempfile::NamedTempFile {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/public/build/assets");
    std::fs::create_dir_all(folder).unwrap();
    let file = tempfile::Builder::new().prefix("test-").suffix(".js").tempfile_in(folder).unwrap();
    std::fs::write(file.path(), content).unwrap();
    file
}

fn address_of(file: &tempfile::NamedTempFile) -> String {
    format!("/build/assets/{}", file.path().file_name().unwrap().to_str().unwrap())
}

/// A built file has the hash of its content in its name, so a browser may keep it for a year. The addresses of stories
/// once caught these files, which have as many parts.
#[laravel::test]
async fn built_files_are_sent_compressed_and_kept_for_a_year(app: Application) {
    let file = built_script(&"const cat = 'Café';\n".repeat(200));
    app.get(address_of(&file))
        .header("accept-encoding", "br, gzip")
        .await
        .assert_ok()
        .assert_header("content-encoding", "br")
        .assert_header_contains("cache-control", "max-age=31536000")
        .assert_header_contains("cache-control", "immutable");
}

/// A page opened before a deployment may ask for a file that is gone. That answer must not be kept for a year.
#[laravel::test]
async fn a_built_file_that_is_not_there_is_not_kept(app: Application) {
    let answer = app.get("/build/assets/not-there.js").await;
    answer.assert_not_found();
    let kept = answer.header("cache-control").unwrap_or_default().to_owned();
    assert!(!kept.contains("immutable") && !kept.contains("max-age=31536000"), "{kept}");
}

#[laravel::test]
async fn a_browser_that_has_the_page_is_told_it_has_not_changed(app: Application) {
    import(&app, &document(), "--publish").await;
    let first = app.get("/en/2026-11").await;
    first
        .assert_header_contains("cache-control", "no-cache")
        .assert_header_contains("cache-control", "public")
        // The same address answers with a page or with its data, so a cache must keep them apart.
        .assert_header_contains("vary", "X-Inertia");
    let etag = first.header("etag").expect("an etag").to_string();
    app.get("/en/2026-11").header("if-none-match", &etag).await.assert_status(304);
}

/// A changed script would be blocked until its new hash is allowed, and the plain list would flash.
#[laravel::test]
async fn a_page_may_load_only_what_it_needs_and_run_the_script_written_in_it(app: Application) {
    let page = app.get("/about").await;
    let text = page.text();
    let script = text.split_once("<script>").unwrap().1.split_once("</script>").unwrap().0;
    let hash = BASE64_STANDARD.encode(Sha256::digest(script));
    let policy = [
        "default-src 'self'",
        &format!("script-src 'self' 'sha256-{hash}'"),
        "style-src 'self' 'unsafe-inline'",
        "img-src 'self' data: https://wikipedia.org https://*.wikipedia.org https://wikimedia.org https://*.wikimedia.org",
        "connect-src 'self' https://*.wikipedia.org",
        "object-src 'none'",
        "base-uri 'self'",
        "form-action 'self'",
        "frame-ancestors 'self'",
    ];
    page.assert_header("content-security-policy", &policy.join("; "))
        .assert_header("referrer-policy", "strict-origin-when-cross-origin");
}
