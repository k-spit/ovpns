use anyhow::{Context, Result};
use std::path::Path;
use std::process::{Command, Stdio};

pub enum ExecutionMode {
    DryRun,
    Run,
}

/// Execute OpenVPN with the selected profile
pub fn execute_openvpn(profile_path: &Path, mode: ExecutionMode) -> Result<()> {
    // Get the directory containing the profile and the filename
    let profile_dir = profile_path
        .parent()
        .context("Failed to get profile directory")?;
    let profile_filename = profile_path
        .file_name()
        .context("Failed to get profile filename")?;

    // Convert to absolute path for display
    let abs_path = std::fs::canonicalize(profile_path)
        .context("Failed to resolve absolute path")?;

    let command_str = format!(
        "cd {} && sudo openvpn --config {}",
        profile_dir.display(),
        profile_filename.to_string_lossy()
    );

    match mode {
        ExecutionMode::DryRun => {
            // Just print the command
            println!("\n[DRY RUN] Would execute:");
            println!("{}", command_str);
            println!("\n(Running from directory: {})", profile_dir.display());
            Ok(())
        }
        ExecutionMode::Run => {
            // Actually execute the command
            println!("\nExecuting: sudo openvpn --config {}", abs_path.display());
            println!("Working directory: {}", profile_dir.display());
            println!("Press Ctrl+C to stop OpenVPN\n");

            let status = Command::new("sudo")
                .arg("openvpn")
                .arg("--config")
                .arg(profile_filename)
                .current_dir(profile_dir) // Set working directory to profile directory
                .stdin(Stdio::inherit())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .status()
                .context("Failed to execute openvpn command")?;

            if status.success() {
                println!("\nOpenVPN exited successfully");
            } else {
                anyhow::bail!("OpenVPN exited with status: {}", status);
            }

            Ok(())
        }
    }
}
