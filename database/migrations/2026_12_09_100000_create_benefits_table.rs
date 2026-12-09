use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("benefits", |table| {
            table.id();
            table.json("name");
            table.json("description");
            table.string("slug").unique();
            table.timestamps();
        })
        .await
}
