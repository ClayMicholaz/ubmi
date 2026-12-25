use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::applications;
use crate::models::{User, Vacancy, VacancyApplication};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let application = applications::current(&user).await?;

    if application.confirmed_at.is_none() {
        return Err(laravel::abort(404));
    }

    let vacancies = Vacancy::query()
        .filter(Vacancy::major.eq(application.major.clone()))
        .get()
        .await?;
    let applications = VacancyApplication::query()
        .filter(VacancyApplication::application_id.eq(application.id))
        .get()
        .await?;

    let recommendations: Vec<_> = application
        .matches
        .iter()
        .flat_map(|matches| matches.0.iter())
        .filter_map(|found| {
            let vacancy = vacancies.iter().find(|vacancy| vacancy.id == found.vacancy_id)?;
            let application = applications
                .iter()
                .find(|application| application.vacancy_id == vacancy.id);
            Some(json!({
                "vacancy": vacancy,
                "reason": found.reason,
                "application_id": application.map(|application| application.id),
                "application_status": application.map(|application| application.status.as_str()),
            }))
        })
        .collect();

    Ok(inertia::render("register/recommendations", props! { recommendations }))
}
