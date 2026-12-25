use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    application_confirmations, auth, profiles, recommendations, vacancy_applications, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/signup", auth::show_signup);
        route.post("/signup", auth::signup);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/profile", profiles::show);
        route.get("/profile/edit", profiles::edit);
        route.patch("/profile", profiles::update);
        route.delete("/profile", profiles::destroy);
        route.get("/register/confirmation", application_confirmations::show);
        route.post("/register/confirmation", application_confirmations::store);
        route.get("/register/recommendations", recommendations::index);
        route.post(
            "/register/recommendations/{vacancy}/application",
            vacancy_applications::store,
        );
        route.delete("/profile/applications/{id}", vacancy_applications::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
