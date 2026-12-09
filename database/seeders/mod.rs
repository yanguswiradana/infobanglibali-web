mod dummy;

use laravel::db::seeder;

pub use dummy::dummy;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    dummy().await?;

    Ok(())
}
