use app::models::Todo;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn api_todos_support_create_read_update_and_delete(app: Application) -> laravel::Result<()> {
    let created = app
        .post("/api/todos")
        .json(json!({
            "title": "Beli kopi",
            "description": "Beli kopi setelah bekerja",
            "is_completed": false,
        }))
        .await;
    created.assert_created().assert_json_path("data.title", "Beli kopi");

    let todo = Todo::query()
        .filter(Todo::title.eq("Beli kopi"))
        .first_or_fail()
        .await?;
    assert!(!todo.is_completed);
    created.assert_json_path("data.id", todo.id);

    app.get(format!("/api/todos/{}", todo.id))
        .await
        .assert_ok()
        .assert_json_path("data.description", "Beli kopi setelah bekerja");
    app.get("/api/todos").await.assert_ok().assert_json_count_at("data", 1);

    app.put(format!("/api/todos/{}", todo.id))
        .json(json!({
            "title": "Kopi selesai",
            "description": "Sudah membeli kopi",
            "is_completed": true,
        }))
        .await
        .assert_ok()
        .assert_json_path("data.title", "Kopi selesai")
        .assert_json_path("data.is_completed", true);

    app.delete(format!("/api/todos/{}", todo.id)).await.assert_no_content();
    app.get(format!("/api/todos/{}", todo.id)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn api_todo_inputs_require_a_title_and_description(app: Application) {
    app.post("/api/todos")
        .json(json!({
            "title": "",
            "description": "",
            "is_completed": false,
        }))
        .await
        .assert_unprocessable();

    app.assert_database_empty("todos").await;
}

#[laravel::test]
async fn api_todos_returns_only_the_50_newest(app: Application) -> laravel::Result<()> {
    let mut newest_id = 0;
    let mut oldest_returned_id = 0;

    for index in 0..51 {
        let todo = create!(Todo {
            title: format!("Todo {index}"),
            description: "Test todo",
            is_completed: false,
        })
        .await?;

        if index == 1 {
            oldest_returned_id = todo.id;
        }
        newest_id = todo.id;
    }

    app.get("/api/todos")
        .await
        .assert_ok()
        .assert_json_count_at("data", 50)
        .assert_json_path("data.0.id", newest_id)
        .assert_json_path("data.49.id", oldest_returned_id);

    Ok(())
}
