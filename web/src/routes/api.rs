use laravel::prelude::*;

use crate::http::handlers::import;
use crate::http::middleware::require_import_token;

pub fn routes(route: &mut Router) {
    route.post("/import/{month}/{lang}", import::store).middleware(require_import_token);
}
