use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};

use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let username = auth.user().await?.map(|user| user.name);

    Ok(inertia::render("Home", props! { username }))
}
