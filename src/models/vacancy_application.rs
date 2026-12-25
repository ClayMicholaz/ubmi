use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct VacancyApplication {
    pub id: u64,
    pub application_id: u64,
    pub vacancy_id: u64,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
