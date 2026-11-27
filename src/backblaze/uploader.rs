use tokio::fs::File;
use tracing::info;

use super::super::utils;
use super::storage::BackBlazeB2Storage;

pub struct BackBlazeB2Uploader {}

impl BackBlazeB2Uploader {
    pub async fn upload_file_as_stream(file_name: &str, path_to_write: &str) -> Result<(), String> {
        let key_id = utils::get_env("BACKBLAZE_KEY_ID");
        let application_key = utils::get_env("BACKBLAZE_APPLICATION_KEY");
        let bucket_region = utils::get_env("BACKBLAZE_BUCKET_REGION");
        let bucket_name = utils::get_env("BACKBLAZE_BUCKET_NAME");

        let mut file = File::open(file_name)
            .await
            .map_err(|e| format!("failed to open file \"{}\"\n\n{}", file_name, e))?;

        let backblaze_bucket =
            BackBlazeB2Storage::new(key_id, application_key, bucket_region, bucket_name);

        backblaze_bucket
            .upload_stream(path_to_write, &mut file)
            .await
            .map_err(|e| format!("failed to upload file \"{}\"\n\n{}", file_name, e))?;

        info!("uploaded file \"{}\" to \"{}\"", file_name, path_to_write);

        Ok(())
    }
}
