use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::Todo;

#[laravel::input(fills = Todo)]
#[validate(anyone)]
pub struct TodoInput {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub description: String,
    #[validate(required)]
    pub is_completed: bool,
}

pub async fn index() -> laravel::Result<Json<Value>> {
    let todos = Todo::query()
        .order_by(Todo::created_at.desc())
        .order_by(Todo::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(json!({ "data": todos })))
}

pub async fn show(Params(id): Params<u64>) -> laravel::Result<Json<Value>> {
    let todo = Todo::query().filter(Todo::id.eq(id)).first_or_fail().await?;

    Ok(Json(json!({ "data": todo })))
}

pub async fn store(Valid(input): Valid<TodoInput>) -> laravel::Result<Created<Value>> {
    let todo = create!(Todo { ..input }).await?;

    Ok(Created(json!({ "data": todo })))
}

pub async fn update(Params(id): Params<u64>, Valid(input): Valid<TodoInput>) -> laravel::Result<Json<Value>> {
    let mut todo = Todo::query().filter(Todo::id.eq(id)).first_or_fail().await?;

    update!(todo { ..input }).await?;

    Ok(Json(json!({ "data": todo })))
}

pub async fn destroy(Params(id): Params<u64>) -> laravel::Result<NoContent> {
    let todo = Todo::query().filter(Todo::id.eq(id)).first_or_fail().await?;
    todo.delete().await?;

    Ok(NoContent)
}
