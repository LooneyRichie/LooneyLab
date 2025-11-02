use anyhow::Result;
use std::path::PathBuf;

/// Utility functions for the Scientific Integrity Suite
pub fn ensure_output_directory(path: &PathBuf) -> Result<()> {
    std::fs::create_dir_all(path)?;
    Ok(())
}

pub fn generate_timestamp() -> String {
    chrono::Utc::now().format("%Y%m%d_%H%M%S").to_string()
}

pub fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect()
}

pub fn calculate_file_hash(path: &PathBuf) -> Result<String> {
    use sha2::{Sha256, Digest};
    
    let content = std::fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&content);
    Ok(format!("{:x}", hasher.finalize())[..16].to_string())
}
