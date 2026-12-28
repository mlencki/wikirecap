use laravel::db::Transaction;

/// What `months:watch` remembers: the runs it started, one for each month, and when it last looked.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("month_runs", |table| {
            table.id();
            table.string("month").length(7);
            table.timestamp("found_at");
            table.timestamp("started_at").nullable();
            table.big_integer("run_id").nullable();
            table.timestamp("ended_at").nullable();
            table.string("conclusion").nullable();
            // Two checks at once can never both record a month, so only one of them starts it.
            table.unique(["month"]);
        })
        .await?;
    // Holds one row, with the id 1.
    tx.schema()
        .create("month_checks", |table| {
            table.id();
            table.timestamp("finished_at").nullable();
            table.timestamp("wait_until").nullable();
        })
        .await
}
