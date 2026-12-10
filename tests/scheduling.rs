use laravel::model::update;
use laravel::testing::prelude::*;

use app::actions::posts::publish_due_posts;
use app::models::{Post, PostStatus};

#[laravel::test]
async fn scheduled_posts_publish_when_due(app: Application) -> laravel::Result<()> {
    let mut post = Post::factory().create().await?;
    update!(post {
        status: PostStatus::Scheduled,
        published_at: laravel::now().timestamp(),
    })
    .await?;

    app.travel(2.minutes());

    assert_eq!(publish_due_posts().await?, 1);

    let post = Post::query()
        .filter(Post::id.eq(post.id))
        .first()
        .await?
        .unwrap();
    assert!(post.is_published());

    Ok(())
}

#[laravel::test]
async fn future_and_draft_posts_stay_unpublished(_app: Application) -> laravel::Result<()> {
    let mut scheduled = Post::factory().create().await?;
    update!(scheduled {
        status: PostStatus::Scheduled,
        published_at: (laravel::now() + 1.hours()).timestamp(),
    })
    .await?;

    let mut draft = Post::factory().create().await?;
    update!(draft {
        published_at: laravel::now().timestamp(),
    })
    .await?;

    assert_eq!(publish_due_posts().await?, 0);

    Ok(())
}
