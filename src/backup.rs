use super::utils;
use crate::{
    config_parser::{BackupFile, Config, ContainerConfig},
    spawn::spawn_child_process,
};

use std::process::Command;

use jiff::ZonedDateTime;

use tracing::{error, info};

pub fn create_backup() -> Result<String, String> {
    let date = {
        let now = ZonedDateTime::now();
        let formatted = now.strftime("%Y-%m-%d_%H-%M-%p");

        info!(
            "creating a new backup with the formatted date \"{}\"",
            &formatted
        );

        formatted.to_string()
    };

    let recipient = utils::get_env("GPG_RECIPIENT");

    let mut command = Command::new("bash");
    command
        .arg("generate_backup.sh")
        .env("GPG_RECIPIENT", recipient)
        .env("DATE", &date);
    spawn_child_process(&mut command)
        .map_err(|e| format!("failed to generate the backup: {}", e))?;

    Ok(format!("{}.tar.zst.gpg", date))
}

pub fn cleanup(file_name: &str) {
    let cleanup = match utils::get_env_without_exit("DO_NOT_CLEANUP") {
        Some(data) => data != "true",
        None => true,
    };

    if !cleanup {
        info!("skipping cleanup");
        return;
    }

    match std::fs::remove_file(file_name) {
        Ok(_) => {
            info!("(cleanup) file \"{}\" deleted", file_name);
        }
        Err(e) => {
            error!("(cleanup) failed to delete file \"{}\"\n\n{}", file_name, e);
        }
    }
}

fn exec_scripts_to_the_container(
    container_name: &str,
    scripts: &[String],
    log: impl Fn(&String),
) -> Result<(), String> {
    for command_str in scripts {
        log(command_str);

        let mut command = Command::new("docker");
        command
            .arg("exec")
            .arg("-i")
            .arg(container_name)
            .arg("sh")
            .arg("-c")
            .arg(command_str);
        spawn_child_process(&mut command)?;
    }

    Ok(())
}

fn copy_container_files(container: &ContainerConfig) -> Result<(), String> {
    if let Some(pre_build_script) = &container.pre_build_script {
        exec_scripts_to_the_container(&container.name, pre_build_script, |script| {
            info!(
                "[{}] running pre-build script: \"{}\"",
                &container.name, script
            );
        })?;
    }

    for BackupFile(target_path, backup_path) in &container.files {
        info!(
            "[{}] creating the local path \"{}\"",
            &container.name, backup_path
        );

        std::fs::create_dir_all(backup_path)
            .map_err(|e| format!("failed to create \"{}\": {}", backup_path, e))?;

        info!("[{}] copying files to the local path", &container.name);

        let mut cp_command = Command::new("docker");
        cp_command
            .arg("cp")
            .arg(format!("{}:{}", container.name, target_path))
            .arg(backup_path);
        spawn_child_process(&mut cp_command)?;

        info!("[{}] done", &container.name);
    }

    Ok(())
}

pub fn create_docker_containers_backup(config: &Config) -> Result<(), String> {
    for container in &config.containers {
        let result = copy_container_files(container);

        // The post-build script also runs after a failure, so it can undo what the pre-build script did.
        let post_result = match &container.post_build_script {
            Some(post_build_script) => {
                exec_scripts_to_the_container(&container.name, post_build_script, |script| {
                    info!(
                        "[{}] running post-build script: \"{}\"",
                        &container.name, script
                    );
                })
            }
            None => Ok(()),
        };

        result
            .and(post_result)
            .map_err(|e| format!("[{}] {}", container.name, e))?;
    }

    Ok(())
}
