mod backblaze;
mod backup;
mod config_parser;
mod ntfy;
mod spawn;
mod utils;

use backblaze::BackBlazeB2Uploader;
use config_parser::get_config;
use tracing::{Level, error, info};
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() {
    // The app only logs at info and above; lower levels are hyper connection-pool noise.
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    match run().await {
        Ok(()) => {
            ntfy::send_notification("Backblaze B2 - Backup Successful ✅").await;
            info!("done");
        }
        Err(e) => {
            error!("{}", e);
            ntfy::send_notification("Backblaze B2 - Backup Failed ⚠️").await;
            std::process::exit(1);
        }
    }
}

async fn run() -> Result<(), String> {
    if let Some(config) = get_config()? {
        info!("config file found");
        backup::create_docker_containers_backup(&config)?;
    }

    let out_file_name = backup::create_backup()?;
    info!("created backup file \"{}\"", &out_file_name);

    let result = BackBlazeB2Uploader::upload_file_as_stream(
        &out_file_name,
        &format!("backups/{}", out_file_name),
    )
    .await;

    backup::cleanup(&out_file_name);

    result
}
