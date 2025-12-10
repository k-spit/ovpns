use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Profile {
    pub name: String,
    pub path: PathBuf,
}

impl Profile {
    pub fn new(name: String, path: PathBuf) -> Self {
        Self { name, path }
    }
}

/// Discover all OpenVPN profiles in a directory (recursively)
pub fn discover_profiles(dir: &Path) -> Result<Vec<Profile>> {
    let mut profiles = Vec::new();

    if !dir.exists() {
        anyhow::bail!("Directory does not exist: {}", dir.display());
    }

    if !dir.is_dir() {
        anyhow::bail!("Path is not a directory: {}", dir.display());
    }

    scan_directory(dir, &mut profiles)?;

    // Sort alphabetically by name
    profiles.sort_by(|a, b| a.name.cmp(&b.name));

    if profiles.is_empty() {
        anyhow::bail!("No .ovpn profiles found in: {}", dir.display());
    }

    Ok(profiles)
}

/// Recursively scan a directory for .ovpn files
fn scan_directory(dir: &Path, profiles: &mut Vec<Profile>) -> Result<()> {
    let entries = std::fs::read_dir(dir)
        .with_context(|| format!("Failed to read directory: {}", dir.display()))?;

    for entry in entries {
        let entry = entry.context("Failed to read directory entry")?;
        let path = entry.path();

        // Skip hidden files and directories (starting with .)
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') {
                continue;
            }
        }

        if path.is_file() {
            // Only include .ovpn files
            if let Some(ext) = path.extension() {
                if ext == "ovpn" {
                    // Create a friendly name from the path
                    let name = generate_profile_name(&path);
                    profiles.push(Profile::new(name, path));
                }
            }
        } else if path.is_dir() {
            // Recursively scan subdirectories
            scan_directory(&path, profiles)?;
        }
    }

    Ok(())
}

/// Generate a user-friendly profile name from the file path
fn generate_profile_name(path: &Path) -> String {
    // Try to get the parent directory name for context
    if let Some(parent) = path.parent() {
        if let Some(parent_name) = parent.file_name().and_then(|n| n.to_str()) {
            if let Some(file_stem) = path.file_stem().and_then(|n| n.to_str()) {
                // If the file is just "openvpn.ovpn", use the parent directory name
                if file_stem == "openvpn" {
                    return parent_name.to_string();
                }
                // Otherwise combine: "parent/filename"
                return format!("{}/{}", parent_name, file_stem);
            }
        }
    }
    
    // Fallback to just the filename
    path.file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or("Unknown")
        .to_string()
}
