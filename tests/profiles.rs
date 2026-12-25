use app::models::{Application as ApplicantProfile, User, Vacancy, VacancyApplication};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

const PROFILE_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4, 0, 0, 0, 181, 28, 12,
    2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 252, 255, 31, 0, 3, 3, 2, 0, 239, 163, 127, 155, 0, 0, 0, 0, 73, 69,
    78, 68, 174, 66, 96, 130,
];

fn account() -> [(&'static str, &'static str); 5] {
    [
        ("name", "Budi"),
        ("username", "budi"),
        ("email", "budi@example.com"),
        ("password", "Password123!"),
        ("password_confirmation", "Password123!"),
    ]
}

#[laravel::test]
async fn signup_creates_an_account_and_profile_completion_is_separate(app: Application) -> laravel::Result<()> {
    let response = app.post("/signup").form(account()).await;
    response.assert_redirect_to("/profile/edit");

    let user = User::query()
        .filter(User::email.eq("budi@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(user.username, "budi");
    response.assert_authenticated_as(&user);

    assert!(
        ApplicantProfile::query()
            .filter(ApplicantProfile::user_id.eq(Some(user.id)))
            .first()
            .await?
            .is_none()
    );
    app.get("/register").await.assert_not_found();
    app.get("/profile")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/profile/edit");
    app.get("/profile/edit")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("profile/Edit");

    Ok(())
}

#[laravel::test]
async fn applicants_can_complete_and_update_their_profile(app: Application) -> laravel::Result<()> {
    let local_disk = storage::fake("local")?;
    let public_disk = storage::fake("public")?;
    let response = app.post("/signup").form(account()).await;
    response.assert_redirect_to("/profile/edit");

    app.patch("/profile")
        .with_cookies_from(&response)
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

    let user = User::query()
        .filter(User::email.eq("budi@example.com"))
        .first_or_fail()
        .await?;
    let old_profile = ApplicantProfile::query()
        .filter(ApplicantProfile::user_id.eq(Some(user.id)))
        .first_or_fail()
        .await?;
    assert_eq!(old_profile.nim.as_deref(), Some("12345678"));

    app.patch("/profile")
        .with_cookies_from(&response)
        .form([
            ("name", "Budi Updated"),
            ("email", "budi.updated@example.com"),
            ("nim", "87654321"),
            ("major", "Informatika"),
            ("age", "21"),
            ("gender", "Laki-laki"),
            ("location", "Jakarta"),
            ("semester", "6"),
            ("experience", "Pengalaman baru"),
            ("skills", "Rust, SQL"),
        ])
        .attach(
            "cv",
            Attachment::from_data(b"%PDF-1.4\nupdated\n%%EOF\n".to_vec(), "updated.pdf"),
        )
        .attach(
            "profile_photo",
            Attachment::from_data(PROFILE_PNG.to_vec(), "profile.png"),
        )
        .await
        .assert_redirect_to("/profile");

    let updated_user = User::query().filter(User::id.eq(user.id)).first_or_fail().await?;
    let updated_profile = ApplicantProfile::query()
        .filter(ApplicantProfile::user_id.eq(Some(user.id)))
        .first_or_fail()
        .await?;
    assert_eq!(updated_user.name, "Budi Updated");
    assert_eq!(updated_user.email, "budi.updated@example.com");
    assert_eq!(updated_profile.email, "budi.updated@example.com");
    assert_eq!(updated_profile.nim.as_deref(), Some("87654321"));
    assert_eq!(updated_profile.age, 21);
    assert_ne!(updated_profile.cv_path, old_profile.cv_path);
    local_disk.assert_missing(&old_profile.cv_path).await;
    local_disk.assert_exists(&updated_profile.cv_path).await;
    let photo_path = updated_profile
        .profile_photo_path
        .as_deref()
        .expect("profile photo was saved");
    public_disk.assert_exists(photo_path).await;
    app.get("/profile").with_cookies_from(&response).await.assert_ok();

    app.post("/logout")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/");
    app.post("/login")
        .form([("username", "budi"), ("password", "Password123!")])
        .await
        .assert_redirect_to("/profile");

    Ok(())
}

#[laravel::test]
async fn a_cv_is_required_to_complete_a_new_profile(app: Application) -> laravel::Result<()> {
    let signup = app.post("/signup").form(account()).await;
    signup.assert_redirect_to("/profile/edit");

    app.patch("/profile")
        .with_cookies_from(&signup)
        .from("/profile/edit")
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
        .await
        .assert_redirect_back_with_errors(&["cv"]);

    let user = User::query()
        .filter(User::email.eq("budi@example.com"))
        .first_or_fail()
        .await?;
    assert!(
        ApplicantProfile::query()
            .filter(ApplicantProfile::user_id.eq(Some(user.id)))
            .first()
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn an_account_without_a_profile_can_be_deleted(app: Application) -> laravel::Result<()> {
    let signup = app.post("/signup").form(account()).await;
    let user = User::query()
        .filter(User::email.eq("budi@example.com"))
        .first_or_fail()
        .await?;

    app.delete("/profile")
        .with_cookies_from(&signup)
        .form([("current_password", "Password123!")])
        .await
        .assert_redirect_to("/");

    app.assert_database_missing("users", json!({ "id": user.id })).await;

    Ok(())
}

#[laravel::test]
async fn applicants_can_delete_their_account_and_related_profile(app: Application) -> laravel::Result<()> {
    let local_disk = storage::fake("local")?;
    let public_disk = storage::fake("public")?;
    let response = app.post("/signup").form(account()).await;
    response.assert_redirect_to("/profile/edit");

    let user = User::query()
        .filter(User::email.eq("budi@example.com"))
        .first_or_fail()
        .await?;
    app.patch("/profile")
        .with_cookies_from(&response)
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
        .attach(
            "profile_photo",
            Attachment::from_data(PROFILE_PNG.to_vec(), "profile.png"),
        )
        .await
        .assert_redirect_to("/register/confirmation");
    let profile = ApplicantProfile::query()
        .filter(ApplicantProfile::user_id.eq(Some(user.id)))
        .first_or_fail()
        .await?;
    let photo_path = profile.profile_photo_path.clone().expect("profile photo was saved");
    let vacancy = create!(Vacancy {
        title: "Magang Backend",
        company: "PT Contoh",
        location: "Jakarta",
        major: "Informatika",
        description: "Membantu tim backend.",
    })
    .await?;
    create!(VacancyApplication {
        application_id: profile.id,
        vacancy_id: vacancy.id,
        status: "pending",
    })
    .await?;

    app.delete("/profile")
        .with_cookies_from(&response)
        .form([("current_password", "Password123!")])
        .await
        .assert_redirect_to("/");

    app.assert_database_missing("users", json!({ "id": user.id })).await;
    app.assert_database_missing("applications", json!({ "id": profile.id }))
        .await;
    app.assert_database_missing("vacancy_applications", json!({ "application_id": profile.id }))
        .await;
    local_disk.assert_missing(&profile.cv_path).await;
    public_disk.assert_missing(&photo_path).await;

    Ok(())
}

#[laravel::test]
async fn applicants_can_log_in_and_log_out(app: Application) -> laravel::Result<()> {
    let signup = app.post("/signup").form(account()).await;
    signup.assert_redirect_to("/profile/edit");

    app.post("/logout")
        .with_cookies_from(&signup)
        .await
        .assert_redirect_to("/");
    let login_by_username = app
        .post("/login")
        .form([("username", "budi"), ("password", "Password123!")])
        .await;
    login_by_username.assert_redirect_to("/profile/edit");

    app.post("/logout")
        .with_cookies_from(&login_by_username)
        .await
        .assert_redirect_to("/");
    let login_by_email = app
        .post("/login")
        .form([("username", "budi@example.com"), ("password", "Password123!")])
        .await;
    login_by_email.assert_redirect_to("/profile/edit");
    app.get("/profile/edit")
        .with_cookies_from(&login_by_email)
        .await
        .assert_ok();

    app.post("/logout")
        .with_cookies_from(&login_by_email)
        .await
        .assert_redirect_to("/");
    app.get("/profile")
        .with_cookies_from(&login_by_email)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn failed_login_shows_a_generic_indonesian_message(app: Application) -> laravel::Result<()> {
    let signup = app.post("/signup").form(account()).await;
    signup.assert_redirect_to("/profile/edit");
    app.post("/logout")
        .with_cookies_from(&signup)
        .await
        .assert_redirect_to("/");

    let failed_login = app
        .post("/login")
        .from("/login")
        .form([("username", "budi"), ("password", "wrong-password")])
        .await;
    failed_login.assert_redirect_back_with_errors(&["username"]);
    app.get("/login")
        .with_cookies_from(&failed_login)
        .await
        .assert_inertia()
        .equals("errors.username", "Username/email atau password salah.");

    Ok(())
}
