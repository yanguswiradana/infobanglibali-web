use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::Post;

#[model]
pub struct Tag {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}
