use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::models::{Application, User};

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, max_length(255))]
    pub username: String,
    #[validate(required)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct SignupForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, alpha_dash, ascii, min_length(3), max_length(30), unique(User::username))]
    pub username: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("auth/Login", props! {})
}

pub async fn show_signup() -> Page {
    inertia::render("auth/Signup", props! {})
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<LoginForm>) -> laravel::Result<Redirect> {
    let user = User::query()
        .filter(User::username.eq(form.username.clone()) | User::email.eq(form.username.clone()))
        .first()
        .await?;
    let login = user
        .as_ref()
        .map_or(form.username.as_str(), |user| user.username.as_str());

    auth.attempt(login, &form.password)
        .throttle(Limit::per_minute(5))
        .await?;

    let user = user.ok_or_else(|| laravel::abort(401))?;
    let profile_exists = Application::query()
        .filter(Application::user_id.eq(Some(user.id)))
        .first()
        .await?;

    Ok(Redirect::to(if profile_exists.is_some() {
        "/profile"
    } else {
        "/profile/edit"
    }))
}

pub async fn signup(auth: Auth<User>, Valid(form): Valid<SignupForm>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        username: &form.username,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(Redirect::to("/profile/edit"))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
