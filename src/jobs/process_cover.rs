use laravel::model::update;
use laravel::queue::{Queueable, job};
use laravel::storage;

use crate::models::Post;

/// Resize an uploaded cover into a web-ready JPEG on the public disk.
///
/// The handler stores the raw upload under `tmp/covers` so the request stays
/// fast; this job does the expensive decode/resize off-request.
#[derive(Queueable)]
pub struct ProcessCover {
    pub post: Post,
    pub original: String,
}

#[job(tries = 3, queue = "media")]
impl ProcessCover {
    async fn handle(self) -> laravel::Result<()> {
        let disk = storage::disk("public")?;
        let bytes = disk.get(&self.original).await?;

        let resized = decode_and_resize(&bytes)?;
        let target = format!("covers/{}.jpg", self.post.slug);
        disk.put(&target, resized).await?;
        let url = disk.url(&target).await?;

        let mut post = self.post;
        update!(post {
            cover: Some(url),
        })
        .await?;

        disk.delete(&self.original).await?;

        Ok(())
    }
}

fn decode_and_resize(bytes: &[u8]) -> laravel::Result<Vec<u8>> {
    let image = image::load_from_memory(bytes).map_err(|error| invalid(&error))?;
    let resized = image.resize(1600, 1600, image::imageops::FilterType::Lanczos3);

    let mut buf = Vec::new();
    resized
        .write_to(
            &mut std::io::Cursor::new(&mut buf),
            image::ImageFormat::Jpeg,
        )
        .map_err(|error| invalid(&error))?;

    Ok(buf)
}

fn invalid(error: &impl std::fmt::Display) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}
