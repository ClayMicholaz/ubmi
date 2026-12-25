use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Vacancy {
    pub id: u64,
    pub title: String,
    pub company: String,
    pub location: String,
    pub major: String,
    pub description: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
