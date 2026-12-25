use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::todos;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/todos", todos::index);
    route.post("/todos", todos::store);
    route.get("/todos/{id}", todos::show);
    route.put("/todos/{id}", todos::update);
    route.delete("/todos/{id}", todos::destroy);
}
