use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activations", |table| {
            table.id();
            table.foreign_id("license_id").constrained().cascade_on_delete();
            table.string("site_url");
            table.timestamp("activated_at");
            table.timestamp("last_checked_at").nullable();
            table.timestamps();

            table.unique(["license_id", "site_url"]);
        })
        .await
}
