use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Post, PostStatus, Tag};

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let tag = Tag::query()
        .filter(Tag::slug.eq(slug))
        .first()
        .await?
        .or_abort(404)?;

    let posts = tag
        .posts()
        .query()
        .with((Post::category, Post::user))
        .filter(Post::status.eq(PostStatus::Published))
        .order_by(Post::published_at.desc())
        .limit(20)
        .get()
        .await?;

    head::merge(Head::new().title(format!("#{}", tag.name)));

    Ok(inertia::render("Tag/Show", props! { tag, posts }))
}
