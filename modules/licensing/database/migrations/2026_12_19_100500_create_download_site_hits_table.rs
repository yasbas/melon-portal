use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("download_site_hits", |table| {
            table.id();
            table.foreign_id("download_url_id").constrained().cascade_on_delete();
            table.foreign_id("activation_id").constrained().cascade_on_delete();
            table.date("hits_date");
            table.integer("daily_hits").default(0);
            table.timestamps();

            table.unique(["download_url_id", "activation_id"]);
        })
        .await
}
