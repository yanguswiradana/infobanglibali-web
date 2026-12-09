use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Post;

#[model]
pub struct Media {
    pub id: u64,
    pub post_id: u64,
    pub path: String,
    pub caption: Option<String>,
    #[default]
    pub sort: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Post>,
}
