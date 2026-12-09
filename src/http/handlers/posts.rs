use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Category, Post, PostStatus};

pub async fn index() -> laravel::Result<Page> {
    let posts = Post::query()
        .with((Post::category, Post::user))
        .filter(Post::status.eq(PostStatus::Published))
        .order_by(Post::published_at.desc())
        .limit(10)
        .get()
        .await?;

    let categories = Category::query()
        .order_by(Category::sort.asc())
        .get()
        .await?;

    Ok(inertia::render("Home/Index", props! { posts, categories }))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let post = Post::query()
        .with((Post::category, Post::user))
        .filter(Post::slug.eq(slug) & Post::status.eq(PostStatus::Published))
        .first()
        .await?
        .or_abort(404)?;

    Ok(inertia::render("Posts/Show", props! { post }))
}
