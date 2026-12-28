use laravel::db::Transaction;

/// Views of an article on every day of a month, from the extract of that month. Raw SQL, because the schema builder
/// has no column for a list of numbers.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE article_views (
            id bigserial PRIMARY KEY,
            lang varchar(2) NOT NULL,
            month varchar(7) NOT NULL,
            title text NOT NULL,
            daily integer[] NOT NULL,
            total bigint NOT NULL,
            from_search bigint NOT NULL,
            from_empty bigint NOT NULL,
            from_internal bigint NOT NULL,
            from_external bigint NOT NULL,
            from_other bigint NOT NULL,
            UNIQUE (lang, month, title)
        )",
    )
    .statement()
    .await?;
    tx.query("CREATE INDEX article_views_lang_title_index ON article_views (lang, title)").statement().await?;
    Ok(())
}
