use laravel::auth::policy;
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, Comment, Media, Tag, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    Draft,
    Scheduled,
    Published,
}

#[model]
pub struct Post {
    pub id: u64,
    pub user_id: u64,
    pub category_id: u64,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub body: String,
    pub cover: Option<String>,
    #[default]
    pub status: PostStatus,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
    #[has_many]
    pub comments: HasMany<Comment>,
    #[has_many]
    pub media: HasMany<Media>,
}

impl Post {
    pub fn is_published(&self) -> bool {
        matches!(self.status, PostStatus::Published)
    }
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    fn before(user: &User, ability: &str) -> Option<bool> {
        if ability == "publish" {
            return None;
        }

        user.is_admin().then_some(true)
    }

    pub fn view(user: Option<&User>, post: &Post) -> bool {
        post.is_published() || user.is_some_and(|user| user.id == post.user_id)
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }

    pub fn publish(user: &User) -> bool {
        user.is_admin()
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            user: User::factory(),
            category: Category::factory(),
            title: fake.sentence(),
            slug: fake.unique().slug(),
            body: fake.paragraph(),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| {
            post.status(PostStatus::Published)
                .published_at(laravel::now())
        })
    }
}
