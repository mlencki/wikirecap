use laravel::db::Connection;

/// Adds what the pages read of a month (`src/imports.rs`), and makes it for the months stored before. Not one
/// transaction: it would keep a running site from reading `months` until the last month is done. So every step can
/// be repeated.
pub async fn migrate(db: &Connection) -> laravel::Result<()> {
    db.query("ALTER TABLE months ADD COLUMN IF NOT EXISTS titles jsonb, ADD COLUMN IF NOT EXISTS overview jsonb")
        .statement()
        .await?;
    db.query(
        "CREATE TABLE IF NOT EXISTS stories (
            id bigserial PRIMARY KEY,
            month_id bigint NOT NULL REFERENCES months ON DELETE CASCADE,
            lead text NOT NULL,
            members jsonb NOT NULL,
            clicks jsonb NOT NULL,
            UNIQUE (month_id, lead)
        )",
    )
    .statement()
    .await?;
    crate::imports::cut_stored_months().await?;
    db.query("ALTER TABLE months ALTER COLUMN titles SET NOT NULL, ALTER COLUMN overview SET NOT NULL")
        .statement()
        .await?;
    Ok(())
}
