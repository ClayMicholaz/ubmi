use laravel::db::seeder;
use laravel::model::create;

use crate::models::{MAJORS, User, Vacancy};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;
    // Data contoh; ganti dengan lowongan asli...
    for major in MAJORS {
        create!(Vacancy {
            title: format!("[Contoh] Magang {major}"),
            company: "Perusahaan Contoh",
            location: "Jakarta",
            major: major,
            description: format!("Lowongan contoh untuk mahasiswa {major}."),
        })
        .await?;
    }
    Ok(())
}
