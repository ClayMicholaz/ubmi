use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("username").nullable().unique();
        })
        .await?;

    tx.query("UPDATE users SET username = email").statement().await?;

    Ok(())
}
