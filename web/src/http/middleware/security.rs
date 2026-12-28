use laravel::http::{Next, Request, Response, middleware};

use crate::config::error_reports::ErrorReports;

/// The one script written in `app.html` itself. After a change of it the browser names the new hash in its console.
/// A hash and not a nonce, which would be new in every answer, so no cache could find a page unchanged.
const SCRIPT_IN_PAGE: &str = "'sha256-Du+OJKJSbdUgz5nrHeWWINvez6XKDDU/tyj/5c2uvwo='";

/// What a page may load and where it may send, besides what the framework forbids by its own headers.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let mut connect = "connect-src 'self' https://*.wikipedia.org".to_owned();
    if let Some(errors) = laravel::config().section::<ErrorReports>().browser_origin() {
        connect += &format!(" {errors}");
    }
    // Wikipedia is for the previews of articles. They, and the loading bar, write styles into the page, so
    // inline styles are allowed.
    let policy = [
        "default-src 'self'",
        &format!("script-src 'self' {SCRIPT_IN_PAGE}"),
        "style-src 'self' 'unsafe-inline'",
        "img-src 'self' data: https://wikipedia.org https://*.wikipedia.org https://wikimedia.org https://*.wikimedia.org",
        &connect,
        "object-src 'none'",
        "base-uri 'self'",
        "form-action 'self'",
        "frame-ancestors 'self'",
    ];
    next.run(request)
        .await
        .with_header("content-security-policy", policy.join("; "))
        .with_header("referrer-policy", "strict-origin-when-cross-origin")
}
