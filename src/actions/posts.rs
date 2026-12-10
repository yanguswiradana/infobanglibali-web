use laravel::model::update;
use laravel::time::{Timestamp, civil, tz::Offset};

use crate::models::{Post, PostStatus};

/// Publish every scheduled post whose time has passed. Returns how many flipped.
pub async fn publish_due_posts() -> laravel::Result<usize> {
    let due = Post::query()
        .filter(Post::status.eq(PostStatus::Scheduled) & Post::published_at.is_past())
        .get()
        .await?;

    let count = due.len();
    for mut post in due {
        update!(post {
            status: PostStatus::Published,
        })
        .await?;
    }

    Ok(count)
}

/// Parse an HTML `datetime-local` value as WITA (UTC+8, zona Bali) into an instant.
pub fn parse_wita_datetime(value: &str) -> laravel::Result<Timestamp> {
    let naive = civil::DateTime::strptime("%Y-%m-%dT%H:%M", value)
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let zoned = naive
        .to_zoned_datetime(
            Offset::from_hours(8)
                .map_err(|error| laravel::Error::msg(error.to_string()))?
                .to_time_zone(),
        )
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    Ok(zoned.timestamp())
}
