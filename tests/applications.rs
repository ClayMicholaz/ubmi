use app::ai::{Matches, VacancyMatcher};
use app::models::{Match, Vacancy};
use laravel::ai::Agent;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;

fn profile(major: &str) -> [(&'static str, String); 10] {
    [
        ("name", "Budi".into()),
        ("email", "budi@example.com".into()),
        ("nim", "12345678".into()),
        ("major", major.into()),
        ("age", "20".into()),
        ("gender", "Laki-laki".into()),
        ("location", "Cikarang".into()),
        ("semester", "5".into()),
        ("experience", "Pengalaman".into()),
        ("skills", "Rust".into()),
    ]
}

#[laravel::test]
async fn the_signup_page_replaces_the_old_register_page(app: Application) {
    app.get("/signup").await.assert_inertia().component("auth/Signup");
    app.get("/register").await.assert_not_found();
}

#[laravel::test]
async fn confirmed_applicants_see_only_vacancies_for_their_major(app: Application) -> laravel::Result<()> {
    let mut ids = Vec::new();
    for (title, major) in [("Backend", "Informatika"), ("Pajak", "Akuntansi")] {
        let vacancy = create!(Vacancy {
            title: title,
            company: "PT Contoh",
            location: "Jakarta",
            major: major,
            description: "Magang",
        })
        .await?;
        ids.push(vacancy.id);
    }

    let matches = ids
        .iter()
        .map(|&vacancy_id| Match {
            vacancy_id,
            reason: "Cocok".into(),
        })
        .collect();
    let fake = VacancyMatcher::fake()
        .reply(Matches { matches })
        .prevent_stray_prompts();

    let registered = app
        .post("/signup")
        .form([
            ("name", "Budi"),
            ("username", "budi"),
            ("email", "budi@example.com"),
            ("password", "Password123!"),
            ("password_confirmation", "Password123!"),
        ])
        .await;
    registered.assert_redirect_to("/profile/edit");
    app.patch("/profile")
        .with_cookies_from(&registered)
        .form(profile("Informatika"))
        .attach("cv", Attachment::from_data(b"%PDF-1.4\n%%EOF\n".to_vec(), "cv.pdf"))
        .await
        .assert_redirect_to("/register/confirmation");

    app.get("/register/recommendations")
        .with_cookies_from(&registered)
        .await
        .assert_not_found();
    app.post("/register/confirmation")
        .with_cookies_from(&registered)
        .await
        .assert_redirect_to("/register/recommendations");
    app.get("/register/recommendations")
        .with_cookies_from(&registered)
        .await
        .assert_ok()
        .assert_see("Backend")
        .assert_dont_see("Pajak");

    fake.assert_prompted(|prompt| !prompt.text().contains("budi@example.com"));

    Ok(())
}

#[laravel::test]
async fn the_cv_must_be_a_pdf(app: Application) {
    let signup = app
        .post("/signup")
        .form([
            ("name", "Budi"),
            ("username", "budi"),
            ("email", "budi@example.com"),
            ("password", "Password123!"),
            ("password_confirmation", "Password123!"),
        ])
        .await;
    signup.assert_redirect_to("/profile/edit");
    app.patch("/profile")
        .with_cookies_from(&signup)
        .from("/profile/edit")
        .form(profile("Informatika"))
        .attach("cv", Attachment::from_data(b"bukan pdf".to_vec(), "cv.pdf"))
        .await
        .assert_redirect_back_with_errors(&["cv"]);
}

#[laravel::test]
async fn visitors_without_an_application_get_nothing(app: Application) {
    app.get("/register/confirmation").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn example_vacancies_show_when_the_ai_is_unavailable(app: Application) -> laravel::Result<()> {
    create!(Vacancy {
        title: "Backend",
        company: "PT Contoh",
        location: "Jakarta",
        major: "Informatika",
        description: "Magang",
    })
    .await?;
    let _fake = VacancyMatcher::fake().prevent_stray_prompts();

    let signup = app
        .post("/signup")
        .form([
            ("name", "Budi"),
            ("username", "budi"),
            ("email", "budi@example.com"),
            ("password", "Password123!"),
            ("password_confirmation", "Password123!"),
        ])
        .await;
    signup.assert_redirect_to("/profile/edit");
    app.patch("/profile")
        .with_cookies_from(&signup)
        .form(profile("Informatika"))
        .attach("cv", Attachment::from_data(b"%PDF-1.4\n%%EOF\n".to_vec(), "cv.pdf"))
        .await
        .assert_redirect_to("/register/confirmation");
    app.post("/register/confirmation")
        .with_cookies_from(&signup)
        .await
        .assert_redirect_to("/register/recommendations");
    app.get("/register/recommendations")
        .with_cookies_from(&signup)
        .await
        .assert_see("belum disaring AI");

    Ok(())
}
