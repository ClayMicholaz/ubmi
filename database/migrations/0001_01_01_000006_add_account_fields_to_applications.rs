use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("applications", |table| {
            table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
            table.string("profile_photo_path").nullable();
        })
        .await
}
