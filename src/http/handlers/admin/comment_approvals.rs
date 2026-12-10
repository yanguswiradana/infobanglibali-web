use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Comment, CommentPolicy, CommentStatus, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut comment: Comment,
) -> laravel::Result<Redirect> {
    user.authorize(CommentPolicy::moderate, ()).await?;

    update!(comment {
        status: CommentStatus::Approved,
    })
    .await?;

    Ok(Redirect::to("/admin/comments"))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut comment: Comment,
) -> laravel::Result<Redirect> {
    user.authorize(CommentPolicy::moderate, ()).await?;

    update!(comment {
        status: CommentStatus::Rejected,
    })
    .await?;

    Ok(Redirect::to("/admin/comments"))
}
