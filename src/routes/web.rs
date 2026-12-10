use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, categories, comments, feeds, pages, posts, tags};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route
            .post("/login", auth::login)
            .middleware(Throttle::per_minute(10).bucket("login"));
    });
    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        route.get("/admin", admin::dashboard::index);
        route.get("/admin/posts", admin::posts::index);
        route.get("/admin/posts/create", admin::posts::create);
        route.post("/admin/posts", admin::posts::store);
        route.get("/admin/posts/{post}/edit", admin::posts::edit);
        route.put("/admin/posts/{post}", admin::posts::update);
        route.delete("/admin/posts/{post}", admin::posts::destroy);
        route.post("/admin/posts/{post}/publish", admin::published_posts::store);
        route.delete(
            "/admin/posts/{post}/publish",
            admin::published_posts::destroy,
        );
        route.get("/admin/comments", admin::comments::index);
        route.delete("/admin/comments/{comment}", admin::comments::destroy);
        route.post(
            "/admin/comments/{comment}/approval",
            admin::comment_approvals::store,
        );
        route.delete(
            "/admin/comments/{comment}/approval",
            admin::comment_approvals::destroy,
        );
    });

    route.get("/", posts::index);
    route.get("/search", posts::search);
    route.get("/rss.xml", feeds::rss);
    route.get("/sitemap.xml", feeds::sitemap);
    route.get("/tentang", pages::tentang);
    route.get("/redaksi", pages::redaksi);
    route.get("/kontak", pages::kontak);
    route.get("/media-partner", pages::media_partner);
    route.get("/kategori/{slug}", categories::show);
    route.get("/tag/{slug}", tags::show);
    route
        .post("/{slug}/comments", comments::store)
        .middleware(Throttle::per_minute(5).bucket("comments"));
    route.get("/{slug}", posts::show);

    route.fallback(async || laravel::abort(404));
}
