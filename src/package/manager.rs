use std::fs;
use std::path::Path;
use toml_edit::{DocumentMut, value};

pub fn install_package(project_root: &Path, package_name: &str) {
    let toml_path = project_root.join("vym.toml");
    if !toml_path.exists() {
        eprintln!("Error: vym.toml not found. Are you in a Vyauma project?");
        return;
    }

    let content = fs::read_to_string(&toml_path).expect("Failed to read vym.toml");
    let mut doc = content.parse::<DocumentMut>().expect("Failed to parse vym.toml");

    if !doc.contains_key("dependencies") {
        doc["dependencies"] = toml_edit::Item::Table(toml_edit::Table::new());
    }

    let client = reqwest::blocking::Client::new();
    println!("Resolving package '{}' from registry...", package_name);
    
    match client.get(&format!("http://127.0.0.1:9090/packages/{}", package_name)).send() {
        Ok(resp) => {
            if resp.status().is_success() {
                if let Ok(versions) = resp.json::<Vec<serde_json::Value>>() {
                    if let Some(latest) = versions.last() {
                        let version = latest["version"].as_str().unwrap_or("0.1.0");
                        let checksum = latest["checksum"].as_str().unwrap_or("unknown");
                        
                        // Update vym.toml
                        doc["dependencies"][package_name] = value(version);
                        fs::write(&toml_path, doc.to_string()).expect("Failed to write vym.toml");
                        
                        // Generate vym.lock
                        let lock_content = format!(
                            "[[package]]\nname = \"{}\"\nversion = \"{}\"\nchecksum = \"{}\"\n",
                            package_name, version, checksum
                        );
                        fs::write(project_root.join("vym.lock"), lock_content).expect("Failed to write vym.lock");
                        
                        println!("Successfully installed {}@{}", package_name, version);
                    } else {
                        println!("Package has no versions published.");
                    }
                }
            } else {
                println!("Error: Package '{}' not found in registry.", package_name);
            }
        }
        Err(e) => println!("Network error connecting to registry: {}", e),
    }
}
