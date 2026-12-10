mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions::posts::publish_due_posts;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(publish_due).every_minute();
}

async fn publish_due() -> laravel::Result<()> {
    publish_due_posts().await?;

    Ok(())
}
