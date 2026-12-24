use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::session::Session;

use crate::http::handlers::application_confirmations;
use crate::models::{Application, MAJORS};

pub const SESSION_KEY: &str = "application_id";

#[laravel::input]
#[validate(anyone)]
pub struct NewApplication {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, one_of(["Informatika", "Sistem Informasi", "Data Science", "Manajemen", "Akuntansi", "Ilmu Komunikasi", "Desain Komunikasi Visual", "Psikologi", "Pariwisata", "Sastra Inggris"]))]
    pub major: String,
    #[validate(required, between(16, 60))]
    pub age: i32,
    #[validate(required, one_of(["Laki-laki", "Perempuan"]))]
    pub gender: String,
    #[validate(required, max_length(100))]
    pub location: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, between(1, 14))]
    pub semester: i32,
    #[validate(max_length(2000))]
    pub experience: Option<String>,
    #[validate(required, max_length(1000))]
    pub skills: String,
    #[validate(mimes("pdf"), max_kilobytes(5120))]
    pub cv: UploadedFile,
}

pub async fn create() -> Page {
    inertia::render("register/form", props! { majors => MAJORS })
}

pub async fn store(session: Session, Valid(input): Valid<NewApplication>) -> laravel::Result<Redirect> {
    let cv_path = input.cv.store("cvs").await?;

    let application = create!(Application {
        name: input.name,
        major: input.major,
        age: input.age,
        gender: input.gender,
        location: input.location,
        email: input.email,
        semester: input.semester,
        experience: input.experience,
        skills: input.skills,
        cv_path: cv_path,
    })
    .await?;

    session.put(SESSION_KEY, application.id);

    Ok(redirect!(application_confirmations::show))
}

/// The application belonging to this browser session.
pub async fn current(session: &Session) -> laravel::Result<Application> {
    let Some(id) = session.get::<u64>(SESSION_KEY) else {
        return Err(laravel::abort(404));
    };

    Application::query()
        .filter(Application::id.eq(id))
        .first_or_fail()
        .await
}
