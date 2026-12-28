use laravel::http::{Next, Request, Response, middleware};

/// Tells browsers to load files of other servers, such as the pictures in the previews of articles, without cookies:
/// neither sent nor kept.
#[middleware]
pub async fn refuse_foreign_cookies(request: Request, next: Next) -> Response {
    next.run(request).await.with_header("cross-origin-embedder-policy", "credentialless")
}
