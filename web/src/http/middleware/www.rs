use laravel::http::{IntoResponse, Next, Redirect, Request, Response, middleware};
use url::Url;

/// Sends a request for the name with `www.` to the same page at the address of the site. The framework answers
/// to the name in `APP_URL` and to its subdomains alike, so without this every page would have two addresses.
#[middleware]
pub async fn one_address(request: Request, next: Next) -> Response {
    let site = &laravel::config().app.url;
    if !is_with_www(&request.host(), site) {
        return next.run(request).await;
    }
    let page = request.uri().path_and_query().map_or("/", |page| page.as_str());
    Redirect::to(format!("{site}{page}")).permanent().into_response()
}

/// Whether this is the name of the site with `www.` before it. A request names its host without the port.
fn is_with_www(host: &str, site: &str) -> bool {
    let Ok(site) = Url::parse(site) else { return false };
    let Some(name) = site.host_str() else { return false };
    host.eq_ignore_ascii_case(&format!("www.{name}"))
}
