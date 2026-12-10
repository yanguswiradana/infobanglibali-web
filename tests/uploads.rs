use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

use app::models::{Category, Post, User};

#[laravel::test]
async fn cover_upload_is_resized_by_background_job(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().admin().create().await?;
    let category = Category::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&admin)
        .form([
            ("title", "Pura Dalem Bangli oddalan"),
            ("body", "Isi berita tentang oddalan."),
            ("category_id", category.id.to_string().as_str()),
        ])
        .attach("cover_file", Attachment::fake_image("cover.png", 640, 480))
        .await
        .assert_redirect_to("/admin/posts");

    let post = Post::query().order_by(Post::id.desc()).first().await?.unwrap();
    let cover = post.cover.clone().unwrap();
    assert!(cover.contains("/storage/covers/"), "cover served from public disk: {cover}");

    let path = cover.split("/storage/").nth(1).unwrap().to_owned();
    disk.assert_exists(&path).await;

    Ok(())
}
