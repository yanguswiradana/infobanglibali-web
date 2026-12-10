use laravel::testing::prelude::*;

use app::models::{Comment, CommentStatus, Post, User};

#[laravel::test]
async fn guest_comments_wait_for_moderation(app: Application) -> laravel::Result<()> {
    let live = Post::factory().published().create().await?;

    app.post(format!("/{}/comments", live.slug))
        .form([("author_name", "Wayan"), ("body", "Rahayu, terima kasih infonya.")])
        .await
        .assert_redirect();

    let comment = Comment::query()
        .filter(Comment::body.eq("Rahayu, terima kasih infonya."))
        .first()
        .await?
        .unwrap();
    assert_eq!(comment.status, CommentStatus::Pending);

    app.get(format!("/{}", live.slug))
        .await
        .assert_ok()
        .assert_dont_see("Rahayu, terima kasih infonya.");

    Ok(())
}

#[laravel::test]
async fn approved_comments_show_on_the_article(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let live = Post::factory().published().create().await?;

    app.post(format!("/{}/comments", live.slug))
        .form([("author_name", "Made"), ("body", "Suksma infonya.")])
        .await;

    let comment = Comment::query()
        .filter(Comment::body.eq("Suksma infonya."))
        .first()
        .await?
        .unwrap();

    app.post(format!("/admin/comments/{}/approval", comment.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/comments");

    app.get(format!("/{}", live.slug))
        .await
        .assert_ok()
        .assert_see("Suksma infonya.");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_moderate_comments(app: Application) -> laravel::Result<()> {
    let live = Post::factory().published().create().await?;

    app.post(format!("/{}/comments", live.slug))
        .form([("author_name", "Nyoman"), ("body", "Spam.")])
        .await;

    let comment = Comment::query()
        .filter(Comment::body.eq("Spam."))
        .first()
        .await?
        .unwrap();

    app.post(format!("/admin/comments/{}/approval", comment.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}
