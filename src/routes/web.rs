use laravel::prelude::*;

use crate::http::handlers::{application_confirmations, applications, recommendations, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/register", applications::create);
    route.post("/register", applications::store);
    route.get("/register/confirmation", application_confirmations::show);
    route.post("/register/confirmation", application_confirmations::store);
    route.get("/register/recommendations", recommendations::index);

    route.fallback(async || laravel::abort(404));
}