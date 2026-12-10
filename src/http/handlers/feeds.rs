use laravel::prelude::*;

use crate::models::{Post, PostStatus};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn base_url() -> String {
    laravel::config().app.url.clone()
}

pub async fn sitemap() -> laravel::Result<Response> {
    let posts = Post::query()
        .filter(Post::status.eq(PostStatus::Published))
        .order_by(Post::published_at.desc())
        .limit(500)
        .get()
        .await?;

    let base = base_url();
    let mut urls = vec![
        (format!("{base}/"), None),
        (format!("{base}/tentang"), None),
        (format!("{base}/redaksi"), None),
        (format!("{base}/kontak"), None),
        (format!("{base}/media-partner"), None),
    ];
    for post in &posts {
        let lastmod = post.published_at.map(|at| at.to_string());
        urls.push((format!("{base}/{}", post.slug), lastmod));
    }

    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for (loc, lastmod) in urls {
        xml.push_str("  <url>\n    <loc>");
        xml.push_str(&escape(&loc));
        xml.push_str("</loc>\n");
        if let Some(lastmod) = lastmod {
            xml.push_str("    <lastmod>");
            xml.push_str(&escape(&lastmod));
            xml.push_str("</lastmod>\n");
        }
        xml.push_str("  </url>\n");
    }
    xml.push_str("</urlset>");

    Ok(xml.with_header("content-type", "application/xml"))
}

pub async fn rss() -> laravel::Result<Response> {
    let posts = Post::query()
        .with((Post::category, Post::user))
        .filter(Post::status.eq(PostStatus::Published))
        .order_by(Post::published_at.desc())
        .limit(20)
        .get()
        .await?;

    let base = base_url();
    let name = laravel::config().app.name.clone();

    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\">\n<channel>\n<title>{}</title>\n<link>{}/</link>\n<description>Kabar Bangli dari Instagram ke web.</description>\n",
        escape(&name),
        escape(&base),
    );
    for post in &posts {
        xml.push_str("<item>\n<title>");
        xml.push_str(&escape(&post.title));
        xml.push_str("</title>\n<link>");
        xml.push_str(&escape(&format!("{}/{}", base, post.slug)));
        xml.push_str("</link>\n<guid>");
        xml.push_str(&escape(&format!("{}/{}", base, post.slug)));
        xml.push_str("</guid>\n");
        if let Some(published_at) = post.published_at {
            xml.push_str("<pubDate>");
            xml.push_str(&escape(&published_at.to_string()));
            xml.push_str("</pubDate>\n");
        }
        if let Some(excerpt) = post.excerpt.as_deref() {
            xml.push_str("<description>");
            xml.push_str(&escape(excerpt));
            xml.push_str("</description>\n");
        }
        xml.push_str("</item>\n");
    }
    xml.push_str("</channel>\n</rss>");

    Ok(xml.with_header("content-type", "application/rss+xml"))
}
