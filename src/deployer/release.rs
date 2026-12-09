use std::error::Error;
use chrono::Utc;

pub fn create_release() -> Result<String, Box<dyn Error>> {
    let timestamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
    Ok(timestamp)
}

pub fn activate(_release_id: &str) -> Result<(), Box<dyn Error>> {
    // In a real environment, we'd symlink the releases/ timestamp to current/
    Ok(())
}
