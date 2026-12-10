use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::posts::parse_wita_datetime;
use crate::models::{Category, Post, PostPolicy, Tag, User};

#[laravel::input(fills = Post)]
#[validate(authorize(PostPolicy::create))]
pub struct NewPost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
    #[validate(required, exists(Category::id))]
    pub category_id: u64,
    pub excerpt: Option<String>,
    pub cover: Option<String>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(date_format("%Y-%m-%dT%H:%M"))]
    pub publish_at: Option<String>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(bail, max_items(20), each(exists(Tag::id)))]
    pub tag_ids: Vec<u64>,
}

#[laravel::input(fills = Post)]
#[validate(authorize(PostPolicy::update, route("post")))]
pub struct UpdatePost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
    #[validate(required, exists(Category::id))]
    pub category_id: u64,
    pub excerpt: Option<String>,
    pub cover: Option<String>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(date_format("%Y-%m-%dT%H:%M"))]
    pub publish_at: Option<String>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(bail, max_items(20), each(exists(Tag::id)))]
    pub tag_ids: Vec<u64>,
}

fn scheduled_at(publish_at: Option<&str>) -> laravel::Result<Option<laravel::time::Timestamp>> {
    match publish_at.filter(|value| !value.is_empty()) {
        Some(value) => Ok(Some(parse_wita_datetime(value)?)),
        None => Ok(None),
    }
}

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut query = Post::query().order_by(Post::updated_at.desc()).limit(50);
    if !user.is_admin() {
        query = query.filter(Post::user_id.eq(user.id));
    }
    let posts = query.with((Post::category, Post::user)).get().await?;

    Ok(inertia::render("Admin/Posts/Index", props! { posts }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(PostPolicy::create, ()).await?;

    let categories = Category::query()
        .order_by(Category::sort.asc())
        .get()
        .await?;
    let tags = Tag::query().order_by(Tag::name.asc()).get().await?;

    Ok(inertia::render(
        "Admin/Posts/Form",
        props! { categories, tags },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewPost>,
) -> laravel::Result<Redirect> {
    let slug = unique_slug(&input.title, None).await?;
    let published_at = scheduled_at(input.publish_at.as_deref())?;

    let post = create!(Post {
        user: &user,
        slug: slug,
        published_at: published_at,
        ..&input
    })
    .await?;

    post.tags().sync(&input.tag_ids).await?;

    Ok(Redirect::to("/admin/posts"))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
) -> laravel::Result<Page> {
    user.authorize(PostPolicy::update, &post).await?;
    post.load(Post::tags).await?;

    let categories = Category::query()
        .order_by(Category::sort.asc())
        .get()
        .await?;
    let tags = Tag::query().order_by(Tag::name.asc()).get().await?;

    Ok(inertia::render(
        "Admin/Posts/Form",
        props! { post, categories, tags },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
    Valid(input): Valid<UpdatePost>,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    let slug = unique_slug(&input.title, Some(post.id)).await?;
    let published_at = scheduled_at(input.publish_at.as_deref())?;

    post.tags().sync(&input.tag_ids).await?;

    update!(post {
        slug: slug,
        published_at: published_at,
        ..&input
    })
    .await?;

    Ok(Redirect::to("/admin/posts"))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    post: Post,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    post.delete().await?;

    Ok(Redirect::to("/admin/posts"))
}

async fn unique_slug(title: &str, ignore: Option<u64>) -> laravel::Result<String> {
    let base = title.slug();
    let mut slug = base.clone();
    let mut n = 2;
    while slug_taken(&slug, ignore).await? {
        slug = format!("{base}-{n}");
        n += 1;
    }
    Ok(slug)
}

async fn slug_taken(slug: &str, ignore: Option<u64>) -> laravel::Result<bool> {
    let mut query = Post::query().filter(Post::slug.eq(slug.to_owned()));
    if let Some(id) = ignore {
        query = query.filter(Post::id.ne(id));
    }
    Ok(query.first().await?.is_some())
}
