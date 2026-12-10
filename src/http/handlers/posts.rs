use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Category, Comment, CommentStatus, Post, PostStatus};

#[laravel::query]
pub struct SearchQuery {
    q: Option<String>,
}

pub async fn search(Query(filters): Query<SearchQuery>) -> laravel::Result<Page> {
    let q = filters.q.unwrap_or_default().trim().to_owned();

    let posts = if q.is_empty() {
        Vec::new()
    } else {
        Post::query()
            .with((Post::category, Post::user))
            .filter(
                Post::status.eq(PostStatus::Published)
                    & (Post::title.contains(q.clone()) | Post::body.contains(q.clone())),
            )
            .order_by(Post::published_at.desc())
            .limit(20)
            .get()
            .await?
    };

    head::merge(Head::new().title(format!("Cari: {q}")));

    Ok(inertia::render("Search/Index", props! { posts, q }))
}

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

    head::merge(Head::new().title("Beranda"));

    Ok(inertia::render("Home/Index", props! { posts, categories }))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let post = Post::query()
        .with((
            Post::category,
            Post::user,
            Post::tags,
            Post::comments.query(|comments| {
                comments
                    .filter(Comment::status.eq(CommentStatus::Approved))
                    .order_by(Comment::created_at.asc())
            }),
        ))
        .filter(Post::slug.eq(slug) & Post::status.eq(PostStatus::Published))
        .first()
        .await?
        .or_abort(404)?;

    let description = post
        .excerpt
        .clone()
        .unwrap_or_else(|| post.body.chars().take(160).collect());

    let mut head = Head::new().title(&post.title).description(&description);
    if let Some(cover) = post.cover.as_deref() {
        head = head.og_image(cover);
    }
    head::merge(head);

    Ok(inertia::render("Posts/Show", props! { post }))
}
