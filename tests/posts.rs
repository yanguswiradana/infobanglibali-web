use laravel::testing::prelude::*;

use app::models::{Category, Post, User};

#[laravel::test]
async fn home_shows_published_posts(app: Application) -> laravel::Result<()> {
    let post = Post::factory().published().create().await?;
    let _draft = Post::factory().create().await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_see(&post.title);

    Ok(())
}

#[laravel::test]
async fn article_page_hides_drafts(app: Application) -> laravel::Result<()> {
    let draft = Post::factory().create().await?;
    let live = Post::factory().published().create().await?;

    app.get(format!("/{}", draft.slug)).await.assert_not_found();
    app.get(format!("/{}", live.slug))
        .await
        .assert_ok()
        .assert_see(&live.title);

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login_from_admin(app: Application) {
    app.get("/admin/posts").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let email = user.email.clone();

    app.post("/login")
        .form([("email", email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/admin/posts");

    Ok(())
}

#[laravel::test]
async fn penulis_can_save_draft_but_not_publish(app: Application) -> laravel::Result<()> {
    let penulis = User::factory().create().await?;
    let category = Category::factory().create().await?;
    let category_id = category.id.to_string();

    app.post("/admin/posts")
        .acting_as(&penulis)
        .form([
            ("title", "Kabar Bangli Dummy"),
            ("body", "Isi berita dummy."),
            ("category_id", category_id.as_str()),
        ])
        .await
        .assert_redirect_to("/admin/posts");

    let post = Post::query()
        .filter(Post::slug.eq("kabar-bangli-dummy".to_owned()))
        .first()
        .await?
        .expect("draft tersimpan");

    assert_eq!(post.user_id, penulis.id);

    app.post(format!("/admin/posts/{}/publish", post.id))
        .acting_as(&penulis)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admin_can_publish(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let post = Post::factory().create().await?;

    app.post(format!("/admin/posts/{}/publish", post.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/posts");

    app.get(format!("/{}", post.slug)).await.assert_ok();

    Ok(())
}
