use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("licenses", |table| {
            table.id();
            table.string("key").unique();
            table.foreign_id("customer_id").constrained().restrict_on_delete();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.string("status").default("active");
            table.timestamp("expires_at").nullable();
            table.integer("site_limit").default(1);
            table.timestamps();
        })
        .await
}
