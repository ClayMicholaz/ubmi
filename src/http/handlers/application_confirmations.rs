use laravel::ai::Agent;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::ai::VacancyMatcher;
use crate::http::handlers::{applications, recommendations};
use crate::models::{Application, Match, User, Vacancy};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let application = applications::current(&user).await?;

    Ok(inertia::render("register/confirm", props! { application }))
}

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let mut application = applications::current(&user).await?;

    if application.confirmed_at.is_none() {
        let matches = find_matches(&application).await?;

        update!(application {
            matches: Some(laravel::db::Json(matches)),
            confirmed_at: Some(laravel::now()),
        })
        .await?;
    }

    Ok(redirect!(recommendations::index))
}

/// Name, age, gender, email, and CV stay out of the prompt to protect privacy and avoid bias.
async fn find_matches(application: &Application) -> laravel::Result<Vec<Match>> {
    let vacancies = Vacancy::query()
        .filter(Vacancy::major.eq(application.major.clone()))
        .get()
        .await?;

    if vacancies.is_empty() {
        return Ok(Vec::new());
    }

    let prompt = json!({
        "major": application.major,
        "semester": application.semester,
        "skills": application.skills,
        "experience": application.experience,
        "vacancies": vacancies,
    });

    let mut matches = match VacancyMatcher.prompt(prompt.to_string()).await {
        Ok(response) => response.output.matches,
        // No AI provider configured yet or it is down, so fall back to the major filter...
        Err(error) => {
            tracing::warn!(%error, "vacancy matching fell back to the major filter");

            vacancies
                .iter()
                .map(|vacancy| Match {
                    vacancy_id: vacancy.id,
                    reason: "Sesuai jurusan Anda (belum disaring AI).".into(),
                })
                .collect()
        }
    };
    matches.retain(|found| vacancies.iter().any(|vacancy| vacancy.id == found.vacancy_id));

    Ok(matches)
}
