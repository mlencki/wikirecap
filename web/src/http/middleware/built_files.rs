use laravel::http::{Next, Request, Response, middleware};

/// Built files have the hash of their content in their names, so a changed file gets a new name.
#[middleware]
pub async fn cache_built_files(request: Request, next: Next) -> Response {
    let built = request.path().starts_with("/build/assets/");
    let response = next.run(request).await;
    if built && response.status().is_success() {
        return response.with_header("cache-control", "public, max-age=31536000, immutable");
    }
    response
}
