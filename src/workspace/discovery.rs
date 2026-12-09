use std::env;
use std::path::{Path, PathBuf};
use std::fs;
use crate::workspace::config::WorkspaceToml;

pub fn find_workspace_root() -> Option<PathBuf> {
    let mut current_dir = env::current_dir().ok()?;
    loop {
        if current_dir.join("vym.workspace.toml").exists() {
            return Some(current_dir);
        }
        if !current_dir.pop() {
            break;
        }
    }
    None
}

pub fn load_workspace_config(root: &Path) -> Result<WorkspaceToml, String> {
    let config_path = root.join("vym.workspace.toml");
    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read {}: {}", config_path.display(), e))?;
    toml::from_str(&content)
        .map_err(|e| format!("Failed to parse {}: {}", config_path.display(), e))
}

pub fn validate_workspace(root: &Path, config: &WorkspaceToml) -> Vec<String> {
    let mut errors = Vec::new();
    let required = ["lang", "runtime", "platform", "os", "cli"];
    
    for req in required.iter() {
        if let Some(comp) = config.components.get(*req) {
            let comp_path = root.join(&comp.path);
            if !comp_path.exists() {
                errors.push(format!("Component '{}' path does not exist: {}", req, comp_path.display()));
            }
        } else {
            errors.push(format!("Missing required component in config: {}", req));
        }
    }
    errors
}
