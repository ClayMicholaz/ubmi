use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("vacancy_applications", |table| {
            table.id();
            table.foreign_id("application_id").constrained().cascade_on_delete();
            table.foreign_id("vacancy_id").constrained().cascade_on_delete();
            table.string("status").default("pending");
            table.timestamps();
            table.unique(["application_id", "vacancy_id"]);
        })
        .await
}
