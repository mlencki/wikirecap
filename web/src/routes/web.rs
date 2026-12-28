use laravel::prelude::*;

use crate::calendar::is_year;
use crate::http::handlers::{about, articles, months, pictures, sitemap, stories, years};
use crate::languages;

pub fn routes(route: &mut Router) {
    // Not `/{lang}/...`, which would also catch `/build/assets/app.js`.
    for lang in languages::codes() {
        route.get(&format!("/pictures/{lang}/{{month}}"), move |Params(month): Params<String>| async move {
            if is_year(&month) {
                years::picture(lang, month).await
            } else {
                pictures::month(lang, month).await
            }
        });
        route.get(
            &format!("/pictures/{lang}/{{month}}/{{lead}}"),
            move |Params((month, lead)): Params<(String, String)>| pictures::story(lang, month, lead),
        );
        route.get(&format!("/{lang}/{{month}}"), move |Params(month): Params<String>| async move {
            if is_year(&month) { years::show(lang, month).await } else { months::show(lang, month).await }
        });
        route.get(
            &format!("/{lang}/{{month}}/{{lead}}"),
            move |Params((month, lead)): Params<(String, String)>| stories::show(lang, month, lead),
        );
        route.get(
            &format!("/{lang}/{{month}}/{{lead}}/{{article}}"),
            move |Params((month, lead, article)): Params<(String, String, String)>| {
                articles::show(lang, month, lead, article)
            },
        );
    }

    route.get("/", months::index);
    route.get("/about", about::show);
    route.get("/sitemap.xml", sitemap::index);
    route.get("/sitemaps/{file}", |Params(file): Params<String>| sitemap::show(file));
    route.get("/robots.txt", sitemap::robots);

    route.fallback(async || laravel::abort(404));
}
