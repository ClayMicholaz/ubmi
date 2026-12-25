use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::applications;
use crate::models::{User, Vacancy, VacancyApplication};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(vacancy_id): Params<u64>,
) -> laravel::Result<Redirect> {
    let application = applications::current(&user).await?;
    let is_recommended = application
        .matches
        .as_ref()
        .is_some_and(|matches| matches.0.iter().any(|matched| matched.vacancy_id == vacancy_id));
    if !is_recommended {
        return Err(laravel::abort(404));
    }

    Vacancy::query()
        .filter(Vacancy::id.eq(vacancy_id) & Vacancy::major.eq(application.major))
        .first_or_fail()
        .await?;

    let mut existing = VacancyApplication::query()
        .filter(VacancyApplication::application_id.eq(application.id) & VacancyApplication::vacancy_id.eq(vacancy_id))
        .first()
        .await?;

    if let Some(application) = &mut existing {
        update!(application { status: "pending" }).await?;
    } else {
        create!(VacancyApplication {
            application_id: application.id,
            vacancy_id,
            status: "pending",
        })
        .await?;
    }

    Ok(Redirect::to("/profile"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let application = applications::current(&user).await?;
    let mut vacancy_application = VacancyApplication::query()
        .filter(
            VacancyApplication::id.eq(id)
                & VacancyApplication::application_id.eq(application.id)
                & VacancyApplication::status.eq("pending"),
        )
        .first_or_fail()
        .await?;

    update!(vacancy_application { status: "withdrawn" }).await?;

    Ok(Redirect::to("/profile"))
}
