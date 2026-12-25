use laravel::ai::Schema;
use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

pub const MAJORS: [&str; 10] = [
    "Informatika",
    "Sistem Informasi",
    "Data Science",
    "Manajemen",
    "Akuntansi",
    "Ilmu Komunikasi",
    "Desain Komunikasi Visual",
    "Psikologi",
    "Pariwisata",
    "Sastra Inggris",
];

#[derive(Debug, Clone, Serialize, Deserialize, Schema)]
pub struct Match {
    pub vacancy_id: u64,
    /// Alasan singkat dalam bahasa Indonesia mengapa lowongan cocok.
    pub reason: String,
}

#[model]
pub struct Application {
    pub id: u64,
    pub user_id: Option<u64>,
    pub name: String,
    pub nim: Option<String>,
    pub major: String,
    pub age: i32,
    pub gender: String,
    pub location: String,
    pub email: String,
    pub semester: i32,
    pub experience: Option<String>,
    pub skills: String,
    #[serde(skip)]
    pub profile_photo_path: Option<String>,
    #[serde(skip)]
    pub cv_path: String,
    pub confirmed_at: Option<Timestamp>,
    pub matches: Option<Json<Vec<Match>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
