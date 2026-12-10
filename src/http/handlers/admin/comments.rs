use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Comment, CommentPolicy, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(CommentPolicy::moderate, ()).await?;

    let comments = Comment::query()
        .with(Comment::post)
        .order_by(Comment::created_at.desc())
        .limit(100)
        .get()
        .await?;

    Ok(inertia::render("Admin/Comments/Index", props! { comments }))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    comment: Comment,
) -> laravel::Result<Redirect> {
    user.authorize(CommentPolicy::moderate, ()).await?;

    comment.delete().await?;

    Ok(Redirect::to("/admin/comments"))
}
