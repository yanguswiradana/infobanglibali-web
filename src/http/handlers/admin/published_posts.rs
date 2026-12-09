use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Post, PostPolicy, PostStatus, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::publish, ()).await?;

    update!(post {
        status: PostStatus::Published,
        published_at: laravel::now(),
    })
    .await?;

    Ok(Redirect::to("/admin/posts"))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::publish, ()).await?;

    update!(post {
        status: PostStatus::Draft,
        published_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    Ok(Redirect::to("/admin/posts"))
}
