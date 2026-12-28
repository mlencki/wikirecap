use laravel::db::Transaction;

/// What a month is made from. Every month stored before is one of stories.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE months ADD COLUMN kind text NOT NULL DEFAULT 'stories'").statement().await?;
    Ok(())
}
