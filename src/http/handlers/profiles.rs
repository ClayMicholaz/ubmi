use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{Application, MAJORS, User, Vacancy, VacancyApplication};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    pub email: String,
    #[validate(required, max_length(30))]
    pub nim: String,
    #[validate(required, one_of(["Informatika", "Sistem Informasi", "Data Science", "Manajemen", "Akuntansi", "Ilmu Komunikasi", "Desain Komunikasi Visual", "Psikologi", "Pariwisata", "Sastra Inggris"]))]
    pub major: String,
    #[validate(required, between(16, 60))]
    pub age: i32,
    #[validate(required, one_of(["Laki-laki", "Perempuan"]))]
    pub gender: String,
    #[validate(required, max_length(100))]
    pub location: String,
    #[validate(required, between(1, 14))]
    pub semester: i32,
    #[validate(max_length(2000))]
    pub experience: Option<String>,
    #[validate(required, max_length(1000))]
    pub skills: String,
    #[validate(mimes("pdf"), max_kilobytes(5120))]
    pub cv: Option<UploadedFile>,
    #[validate(image, max_kilobytes(2048))]
    pub profile_photo: Option<UploadedFile>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    pub current_password: Password,
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let Some(application) = Application::query()
        .filter(Application::user_id.eq(Some(user.id)))
        .first()
        .await?
    else {
        return Ok(Redirect::to("/profile/edit").into_response());
    };

    let vacancy_applications = VacancyApplication::query()
        .filter(VacancyApplication::application_id.eq(application.id))
        .order_by(VacancyApplication::created_at.desc())
        .get()
        .await?;
    let vacancy_ids: Vec<_> = vacancy_applications
        .iter()
        .map(|application| application.vacancy_id)
        .collect();
    let vacancies = if vacancy_ids.is_empty() {
        Vec::new()
    } else {
        Vacancy::query().filter(Vacancy::id.is_in(&vacancy_ids)).get().await?
    };
    let submitted_applications: Vec<_> = vacancy_applications
        .iter()
        .filter_map(|application| {
            let vacancy = vacancies.iter().find(|vacancy| vacancy.id == application.vacancy_id)?;
            Some(json!({
                "id": application.id,
                "status": application.status,
                "vacancy": vacancy,
            }))
        })
        .collect();
    let profile_photo_url = match application.profile_photo_path.as_deref() {
        Some(path) => Some(storage::disk("public")?.url(path).await?),
        None => None,
    };
    let cv_url = storage::temporary_url(&application.cv_path, 30.minutes()).await?;

    Ok(inertia::render(
        "profile/Show",
        props! { application, profile_photo_url, cv_url, submitted_applications },
    )
    .into_response())
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let application = Application::query()
        .filter(Application::user_id.eq(Some(user.id)))
        .first()
        .await?;

    Ok(inertia::render(
        "profile/Edit",
        props! { application, name => user.name, email => user.email, majors => MAJORS },
    ))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let application = Application::query()
        .filter(Application::user_id.eq(Some(user.id)))
        .first()
        .await?;
    let is_new_profile = application.is_none();
    if application.is_none() && input.cv.is_none() {
        invalid!(cv => "Upload a PDF CV to complete your profile.");
    }

    let old_cv_path = application.as_ref().map(|application| application.cv_path.clone());
    let old_photo_path = application
        .as_ref()
        .and_then(|application| application.profile_photo_path.clone());
    let new_cv_path = match input.cv {
        Some(cv) => Some(cv.store("cvs").await?),
        None => None,
    };
    let new_photo_path = match input.profile_photo {
        Some(photo) => Some(photo.store("profile-photos").disk("public").await?),
        None => None,
    };
    let replaced_cv = new_cv_path.is_some();

    update!(user {
        name: input.name.clone(),
        email: input.email.clone(),
    })
    .await?;

    let Some(cv_path) = new_cv_path.clone().or_else(|| old_cv_path.clone()) else {
        invalid!(cv => "Upload a PDF CV to complete your profile.");
    };
    let profile_photo_path = new_photo_path.clone().or(old_photo_path.clone());
    if let Some(mut application) = application {
        update!(application {
            name: input.name,
            email: input.email,
            nim: Some(input.nim),
            major: input.major,
            age: input.age,
            gender: input.gender,
            location: input.location,
            semester: input.semester,
            experience: input.experience,
            skills: input.skills,
            cv_path: cv_path,
            profile_photo_path: profile_photo_path,
        })
        .await?;
    } else {
        create!(Application {
            user_id: Some(user.id),
            name: input.name,
            nim: Some(input.nim),
            major: input.major,
            age: input.age,
            gender: input.gender,
            location: input.location,
            email: input.email,
            semester: input.semester,
            experience: input.experience,
            skills: input.skills,
            profile_photo_path: profile_photo_path,
            cv_path: cv_path,
        })
        .await?;
    }

    if replaced_cv && let Some(old_cv_path) = old_cv_path {
        storage::delete(&old_cv_path).await?;
    }
    if new_photo_path.is_some()
        && let Some(path) = old_photo_path
    {
        storage::disk("public")?.delete(&path).await?;
    }

    Ok(Redirect::to(if is_new_profile {
        "/register/confirmation"
    } else {
        "/profile"
    }))
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(_input): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    let application = Application::query()
        .filter(Application::user_id.eq(Some(user.id)))
        .first()
        .await?;

    auth.logout().await?;
    user.delete().await?;

    if let Some(application) = application {
        storage::delete(&application.cv_path).await?;
        if let Some(path) = application.profile_photo_path {
            storage::disk("public")?.delete(&path).await?;
        }
    }

    Ok(Redirect::to("/"))
}
