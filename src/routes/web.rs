use laravel::prelude::*;

use crate::http::handlers::landing;

pub fn routes(route: &mut Router) {
    route.get("/", landing::show);

    route.fallback(async || laravel::abort(404));
}
