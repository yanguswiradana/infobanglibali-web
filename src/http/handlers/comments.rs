use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::models::{Comment, Post, PostStatus, User};

#[laravel::input(fills = Comment)]
#[validate(anyone)]
pub struct NewComment {
    #[validate(required, max_length(100))]
    pub author_name: String,
    #[validate(required, max_length(2000))]
    pub body: String,
}

pub async fn store(
    Params(slug): Params<String>,
    input: ValidRequest<NewComment>,
) -> laravel::Result<Redirect> {
    let post = Post::query()
        .filter(Post::slug.eq(slug) & Post::status.eq(PostStatus::Published))
        .first()
        .await?
        .or_abort(404)?;

    let (form, request) = input.into_parts();
    let user: Option<User> = request.user().await?;

    create!(Comment {
        post: &post,
        user_id: user.map(|user| user.id),
        ..form
    })
    .await?;

    inertia::flash("toast", "Komentar terkirim, menunggu moderasi.")?;

    Ok(Redirect::back())
}
