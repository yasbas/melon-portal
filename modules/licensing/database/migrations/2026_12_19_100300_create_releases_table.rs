use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("releases", |table| {
            table.id();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.string("name");
            table.string("slug");
            table.string("author");
            table.string("author_profile");
            table.string("version");
            table.string("requires");
            table.string("tested");
            table.string("rating");
            table.integer("num_ratings");
            table.string("requires_php");
            table.timestamp("last_updated");
            table.text("section_description");
            table.text("section_installation");
            table.text("section_changelog");
            table.string("banner_low");
            table.string("banner_high");
            table.boolean("published").default(false);
            table.boolean("archived").default(false);
            table.integer("downloads").default(0);
            table.string("file_path").nullable();
            table.timestamps();
        })
        .await
}
