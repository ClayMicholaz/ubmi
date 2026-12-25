use app::ai::{Matches, VacancyMatcher};
use app::models::{Match, Vacancy, VacancyApplication};
use laravel::ai::Agent;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn applicants_can_apply_for_and_withdraw_a_recommended_vacancy(app: Application) -> laravel::Result<()> {
    let _local_disk = storage::fake("local")?;
    let vacancy = create!(Vacancy {
        title: "Magang Backend",
        company: "PT Contoh",
        location: "Jakarta",
        major: "Informatika",
        description: "Membantu tim backend.",
    })
    .await?;
    let fake = VacancyMatcher::fake()
        .reply(Matches {
            matches: vec![Match {
                vacancy_id: vacancy.id,
                reason: "Sesuai skills.".into(),
            }],
        })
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
        .form([
            ("name", "Budi"),
            ("email", "budi@example.com"),
            ("nim", "12345678"),
            ("major", "Informatika"),
            ("age", "20"),
            ("gender", "Laki-laki"),
            ("location", "Cikarang"),
            ("semester", "5"),
            ("experience", "Pengalaman"),
            ("skills", "Rust"),
        ])
        .attach("cv", Attachment::from_data(b"%PDF-1.4\n%%EOF\n".to_vec(), "cv.pdf"))
        .await
        .assert_redirect_to("/register/confirmation");

    app.post("/register/confirmation")
        .with_cookies_from(&registered)
        .await
        .assert_redirect_to("/register/recommendations");
    app.post(format!("/register/recommendations/{}/application", vacancy.id))
        .with_cookies_from(&registered)
        .await
        .assert_redirect_to("/profile");

    let application = VacancyApplication::query()
        .filter(VacancyApplication::vacancy_id.eq(vacancy.id))
        .first_or_fail()
        .await?;
    assert_eq!(application.status, "pending");
    app.get("/profile")
        .with_cookies_from(&registered)
        .await
        .assert_ok()
        .assert_inertia()
        .component("profile/Show")
        .equals("submitted_applications.0.status", "pending")
        .equals("submitted_applications.0.vacancy.title", "Magang Backend");

    app.delete(format!("/profile/applications/{}", application.id))
        .with_cookies_from(&registered)
        .await
        .assert_redirect_to("/profile");

    let application = VacancyApplication::query()
        .filter(VacancyApplication::id.eq(application.id))
        .first_or_fail()
        .await?;
    assert_eq!(application.status, "withdrawn");
    app.post(format!("/register/recommendations/{}/application", vacancy.id))
        .with_cookies_from(&registered)
        .await
        .assert_redirect_to("/profile");
    let application = VacancyApplication::query()
        .filter(VacancyApplication::id.eq(application.id))
        .first_or_fail()
        .await?;
    assert_eq!(application.status, "pending");
    fake.assert_prompted(|prompt| prompt.text().contains("Magang Backend"));
    Ok(())
}
