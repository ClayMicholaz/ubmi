use crate::models::{Application, User};

/// The application belonging to the authenticated user.
pub async fn current(user: &User) -> laravel::Result<Application> {
    Application::query()
        .filter(Application::user_id.eq(Some(user.id)))
        .first_or_fail()
        .await
}
