use laravel::auth::policy;
use laravel::model::{BelongsTo, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Post, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CommentStatus {
    Pending,
    Approved,
    Rejected,
}

#[model]
pub struct Comment {
    pub id: u64,
    pub post_id: u64,
    pub user_id: Option<u64>,
    pub author_name: Option<String>,
    pub body: String,
    #[default]
    pub status: CommentStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Post>,
}

pub struct CommentPolicy;

#[policy]
impl CommentPolicy {
    pub fn moderate(user: &User) -> bool {
        user.is_admin()
    }
}
