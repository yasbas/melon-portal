use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("download_urls", |table| {
            table.id();
            table.string("slug").unique();
            table.foreign_id("license_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.integer("daily_hits").default(0);
            table.integer("total_hits").default(0);
            table.date("reset_date").nullable();
            table.timestamps();

            table.unique(["license_id", "product_id"]);
        })
        .await
}
