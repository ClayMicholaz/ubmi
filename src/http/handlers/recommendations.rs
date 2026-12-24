use laravel::inertia::{self, Page, props};
use laravel::session::Session;
use serde_json::json;

use crate::http::handlers::applications;
use crate::models::Vacancy;

pub async fn index(session: Session) -> laravel::Result<Page> {
    let application = applications::current(&session).await?;

    if application.confirmed_at.is_none() {
        return Err(laravel::abort(404));
    }

    let vacancies = Vacancy::query()
        .filter(Vacancy::major.eq(application.major.clone()))
        .get()
        .await?;

    let recommendations: Vec<_> = application
        .matches
        .iter()
        .flat_map(|matches| matches.0.iter())
        .filter_map(|found| {
            let vacancy = vacancies.iter().find(|vacancy| vacancy.id == found.vacancy_id)?;
            Some(json!({ "vacancy": vacancy, "reason": found.reason }))
        })
        .collect();

    Ok(inertia::render("register/recommendations", props! { recommendations }))
}
