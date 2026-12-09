use toml_edit::{DocumentMut, Item, Array};
use std::fs;
use crate::core::workspace::get_workspace_root;
use std::path::PathBuf;

fn get_manifest_path(workspace: Option<&str>) -> Result<PathBuf, String> {
    let current = std::env::current_dir().map_err(|e| e.to_string())?;
    let root = get_workspace_root().unwrap_or(current.clone());
    if let Some(ws) = workspace {
        let path = root.join("packages").join(ws).join("vym.toml");
        if path.exists() { return Ok(path); }
        let app_path = root.join("apps").join(ws).join("vym.toml");
        if app_path.exists() { return Ok(app_path); }
    }
    let local = current.join("vym.toml");
    if local.exists() { return Ok(local); }
    Ok(root.join("vym.toml"))
}

pub fn add_dependency(pkg: &str, dev: bool, workspace: Option<&str>) -> Result<(), String> {
    let path = get_manifest_path(workspace)?;
    if !path.exists() { return Ok(()); }
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut doc = content.parse::<DocumentMut>().map_err(|e| e.to_string())?;
    
    let key = if dev { "devDependencies" } else { "dependencies" };
    
    if doc.get(key).is_none() {
        let mut arr = Array::new();
        arr.push(pkg);
        doc[key] = Item::Value(toml_edit::Value::Array(arr));
    } else if let Some(arr) = doc[key].as_array_mut() {
        let mut found = false;
        for item in arr.iter() {
            if let Some(s) = item.as_str() {
                if s == pkg { found = true; break; }
            }
        }
        if !found { arr.push(pkg); }
    }
    
    fs::write(&path, doc.to_string()).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn remove_dependency(pkg: &str, workspace: Option<&str>) -> Result<(), String> {
    let path = get_manifest_path(workspace)?;
    if !path.exists() { return Ok(()); }
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut doc = content.parse::<DocumentMut>().map_err(|e| e.to_string())?;
    
    for key in &["dependencies", "devDependencies"] {
        if let Some(arr) = doc.get_mut(key).and_then(|i| i.as_array_mut()) {
            let mut idx = None;
            for (i, item) in arr.iter().enumerate() {
                if let Some(s) = item.as_str() {
                    if s == pkg { idx = Some(i); break; }
                }
            }
            if let Some(i) = idx { arr.remove(i); }
        }
    }
    
    fs::write(&path, doc.to_string()).map_err(|e| e.to_string())?;
    Ok(())
}
