use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.text("description").nullable();
            table.integer("sort").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().restrict_on_delete();
            table.foreign_id("category_id").constrained().restrict_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.text("excerpt").nullable();
            table.text("body");
            table.string("cover").nullable();
            table.string("status").default("draft");
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.index(["status", "published_at"]);
        })
        .await?;

    tx.schema()
        .create("post_tag", |table| {
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();

            table.unique(["post_id", "tag_id"]);
        })
        .await?;

    tx.schema()
        .create("media", |table| {
            table.id();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.string("path");
            table.string("caption").nullable();
            table.integer("sort").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("comments", |table| {
            table.id();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table
                .foreign_id("user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("author_name").nullable();
            table.text("body");
            table.string("status").default("pending");
            table.timestamps();

            table.index(["post_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("key").unique();
            table.text("value").nullable();
            table.timestamps();
        })
        .await
}
