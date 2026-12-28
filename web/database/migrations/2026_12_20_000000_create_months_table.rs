use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("months", |table| {
            table.id();
            table.string("month").length(7);
            table.string("lang").length(2);
            table.boolean("published").default(false);
            table.jsonb("proposal");
            table.timestamps();
            table.unique(["month", "lang"]);
        })
        .await
}
