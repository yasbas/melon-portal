use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("activations", |table| {
            table.string("status").default("approved");
            table.integer("total_requests").default(0);
            table.string("kind_override").nullable();
        })
        .await
}
