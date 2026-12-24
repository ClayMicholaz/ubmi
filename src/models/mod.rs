mod application;
mod user;
mod vacancy;

pub use application::{Application, MAJORS, Match};
pub use user::{User, UserFactory};
pub use vacancy::Vacancy;
