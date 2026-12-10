use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn dashboard_shows_editorial_stats(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Dashboard")
        .has("published")
        .has("pending_comments");

    Ok(())
}

#[laravel::test]
async fn dashboard_requires_admin(app: Application) -> laravel::Result<()> {
    let penulis = User::factory().create().await?;

    app.get("/admin")
        .acting_as(&penulis)
        .await
        .assert_forbidden();

    Ok(())
}
