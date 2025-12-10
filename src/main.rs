mod executor;
mod profile;
mod ui;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "ovpn-select")]
#[command(about = "OpenVPN Profile Selector - TUI for selecting and launching OpenVPN profiles", long_about = None)]
struct Args {
    /// Directory containing OpenVPN profiles
    #[arg(short, long, env = "OVPN_PROFILE_DIR", default_value = "profiles")]
    dir: PathBuf,

    /// Actually run OpenVPN (default is dry-run)
    #[arg(long, conflicts_with = "dry_run")]
    run: bool,

    /// Only print the command that would be executed (default)
    #[arg(long, conflicts_with = "run")]
    dry_run: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Determine execution mode (default is dry-run)
    let mode = if args.run {
        executor::ExecutionMode::Run
    } else {
        executor::ExecutionMode::DryRun
    };

    // Discover profiles
    let profiles = profile::discover_profiles(&args.dir)
        .with_context(|| format!("Failed to discover profiles in: {}", args.dir.display()))?;

    println!("Found {} profile(s)", profiles.len());

    // Run TUI to select profile
    let selected_profile = ui::run_ui(profiles)?;

    // Execute if a profile was selected
    if let Some(profile) = selected_profile {
        println!("\nSelected: {}", profile.name);
        executor::execute_openvpn(&profile.path, mode)?;
    } else {
        println!("\nNo profile selected. Exiting.");
    }

    Ok(())
}
