use laravel::testing::prelude::*;

use app::models::{Post, Tag};

#[laravel::test]
async fn search_finds_matching_published_posts(app: Application) -> laravel::Result<()> {
    let live = Post::factory().published().create().await?;
    let word = live.title.split_whitespace().next().unwrap_or(&live.title);

    app.get(format!("/search?q={word}"))
        .await
        .assert_ok()
        .assert_see(&live.title);

    Ok(())
}

#[laravel::test]
async fn search_without_query_renders_form(app: Application) {
    app.get("/search").await.assert_ok();
}

#[laravel::test]
async fn tag_page_lists_tagged_posts(app: Application) -> laravel::Result<()> {
    let tag = Tag::factory().create().await?;
    let live = Post::factory().published().create().await?;
    live.tags().attach(&tag).await?;

    app.get(format!("/tag/{}", tag.slug))
        .await
        .assert_ok()
        .assert_see(&live.title);

    Ok(())
}

#[laravel::test]
async fn static_pages_render(app: Application) {
    for path in ["/tentang", "/redaksi", "/kontak", "/media-partner"] {
        app.get(path).await.assert_ok();
    }
}

#[laravel::test]
async fn sitemap_lists_published_posts(app: Application) -> laravel::Result<()> {
    let live = Post::factory().published().create().await?;

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml")
        .assert_see(&live.slug);

    Ok(())
}

#[laravel::test]
async fn rss_returns_feed_with_published_posts(app: Application) -> laravel::Result<()> {
    let live = Post::factory().published().create().await?;

    app.get("/rss.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/rss+xml")
        .assert_see(&live.title);

    Ok(())
}
