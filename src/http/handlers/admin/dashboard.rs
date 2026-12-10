use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Comment, CommentPolicy, CommentStatus, Post, PostStatus, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(CommentPolicy::moderate, ()).await?;

    let drafts = Post::query()
        .filter(Post::status.eq(PostStatus::Draft))
        .count()
        .await?;
    let scheduled = Post::query()
        .filter(Post::status.eq(PostStatus::Scheduled))
        .count()
        .await?;
    let published = Post::query()
        .filter(Post::status.eq(PostStatus::Published))
        .count()
        .await?;
    let pending_comments = Comment::query()
        .filter(Comment::status.eq(CommentStatus::Pending))
        .count()
        .await?;

    let latest = Post::query()
        .with((Post::category, Post::user))
        .order_by(Post::updated_at.desc())
        .limit(5)
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Dashboard",
        props! { drafts, scheduled, published, pending_comments, latest },
    ))
}
