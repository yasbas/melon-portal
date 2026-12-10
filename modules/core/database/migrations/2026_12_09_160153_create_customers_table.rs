use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .nullable()
                .unique()
                .constrained()
                .null_on_delete();
            table.string("name");
            table.string("email").unique();
            table.string("company").nullable();
            table.timestamps();
        })
        .await
}
