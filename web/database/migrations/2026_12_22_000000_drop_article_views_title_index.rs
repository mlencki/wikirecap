use laravel::db::Transaction;

/// Every query names a language and a month, so all of them use the unique index.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("DROP INDEX article_views_lang_title_index").statement().await?;
    Ok(())
}
