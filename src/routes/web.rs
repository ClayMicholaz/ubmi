use laravel::prelude::*;

use crate::http::handlers::{home, landing};

pub fn routes(route: &mut Router) {
    route.get("/", landing::show);
    route.get("/home", home::show);

    route.fallback(async || laravel::abort(404));
}
