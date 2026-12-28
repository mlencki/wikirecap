use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};
use subtle::ConstantTimeEq;

use crate::config::import::Import;

/// Lets only the monthly run through. Runs before the files are read, so nobody else can make the server keep them.
#[middleware]
pub async fn require_import_token(
    import: Section<Import>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let given = request.bearer_token().unwrap_or_default();
    let is_right =
        import.token().is_some_and(|expected| bool::from(given.as_bytes().ct_eq(expected.as_bytes())));
    if !is_right {
        return Err(laravel::abort(401)
            .with_header("www-authenticate", "Bearer")
            .with_header("cache-control", "no-store"));
    }
    Ok(next.run(request).await.with_header("cache-control", "no-store"))
}
