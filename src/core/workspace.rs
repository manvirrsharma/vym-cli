use std::fs;
use std::path::PathBuf;
use toml_edit::DocumentMut;

pub fn get_workspace_root() -> Result<PathBuf, String> {
    let mut current_dir = std::env::current_dir().map_err(|e| e.to_string())?;
    
    loop {
        if current_dir.join("vym.toml").exists() {
            return Ok(current_dir);
        }
        if !current_dir.pop() {
            break;
        }
    }
    
    Err("Not inside a Vyauma workspace (vym.toml not found in any parent directory).".into())
}

pub fn add_package_to_workspace(package_path: &str) -> Result<(), String> {
    let root = get_workspace_root()?;
    let toml_path = root.join("vym.toml");
    
    let content = fs::read_to_string(&toml_path).map_err(|e| e.to_string())?;
    let mut doc = content.parse::<DocumentMut>().map_err(|e| e.to_string())?;
    
    // Ensure [workspace] exists
    if !doc.contains_key("workspace") {
        doc["workspace"] = toml_edit::Item::Table(toml_edit::Table::new());
    }
    
    // Ensure packages array exists under [workspace]
    let packages = doc["workspace"].as_table_mut().unwrap().entry("packages").or_insert(toml_edit::Item::Value(toml_edit::Value::Array(toml_edit::Array::new())));
    
    if let Some(arr) = packages.as_array_mut() {
        // Prevent duplicates
        let mut exists = false;
        for item in arr.iter() {
            if let Some(s) = item.as_str() {
                if s == package_path {
                    exists = true;
                    break;
                }
            }
        }
        
        if !exists {
            arr.push(package_path);
            fs::write(&toml_path, doc.to_string()).map_err(|e| e.to_string())?;
        }
    }
    
    Ok(())
}
