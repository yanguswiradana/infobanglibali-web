use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Category, Post, PostStatus};

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let category = Category::query()
        .filter(Category::slug.eq(slug))
        .first()
        .await?
        .or_abort(404)?;

    let posts = Post::query()
        .with((Post::category, Post::user))
        .filter(Post::category_id.eq(category.id) & Post::status.eq(PostStatus::Published))
        .order_by(Post::published_at.desc())
        .limit(12)
        .get()
        .await?;

    head::merge(Head::new().title(&category.name));

    Ok(inertia::render("Category/Show", props! { category, posts }))
}
