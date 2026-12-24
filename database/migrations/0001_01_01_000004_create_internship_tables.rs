use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("applications", |table| {
            table.id();
            table.string("name");
            table.string("major");
            table.integer("age");
            table.string("gender");
            table.string("location");
            table.string("email");
            table.integer("semester");
            table.text("experience").nullable();
            table.text("skills");
            table.string("cv_path");
            table.timestamp("confirmed_at").nullable();
            table.json("matches").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("vacancies", |table| {
            table.id();
            table.string("title");
            table.string("company");
            table.string("location");
            table.string("major");
            table.text("description");
            table.timestamps();
        })
        .await
}