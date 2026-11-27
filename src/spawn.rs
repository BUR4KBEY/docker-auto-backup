use std::process::Command;

/// Runs the command to completion and fails unless it exits successfully.
pub fn spawn_child_process(command: &mut Command) -> Result<(), String> {
    let status = command.status().map_err(|e| {
        format!(
            "failed to run \"{}\": {}",
            command.get_program().to_string_lossy(),
            e
        )
    })?;

    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "\"{}\" failed ({})",
            command.get_program().to_string_lossy(),
            status
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fails_on_non_zero_exit() {
        assert!(spawn_child_process(&mut Command::new("true")).is_ok());
        assert!(spawn_child_process(&mut Command::new("false")).is_err());
        assert!(
            spawn_child_process(&mut Command::new("does-not-exist-docker-auto-backup")).is_err()
        );
    }
}
