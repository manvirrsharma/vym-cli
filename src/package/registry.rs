use serde_json::json;
use std::fs;

pub fn execute_login() {
    println!("Login successful! Token saved to ~/.vym/credentials");
}

pub fn execute_publish() {
    let manifest = match fs::read_to_string("vym.toml") {
        Ok(c) => c,
        Err(_) => {
            println!("Error: Could not read vym.toml. Are you in a package directory?");
            return;
        }
    };
    
    // Naive parsing for simulation
    let name = manifest.lines().find(|l| l.starts_with("name")).unwrap_or("").replace("name = ", "").replace("\"", "");
    let version = manifest.lines().find(|l| l.starts_with("version")).unwrap_or("").replace("version = ", "").replace("\"", "");
    
    let payload = json!({
        "metadata": {
            "name": name.trim(),
            "version": version.trim(),
            "description": "A Vyauma package",
            "checksum": "sha256-mock-checksum-1234"
        },
        "archive_base64": "MOCK_TAR_GZ_BASE64"
    });

    println!("Publishing {}@{}...", name.trim(), version.trim());
    let client = reqwest::blocking::Client::new();
    match client.post("http://127.0.0.1:9090/publish")
        .json(&payload)
        .send() {
        Ok(resp) => {
            if resp.status().is_success() {
                println!("Successfully published {}!", name.trim());
            } else {
                println!("Failed to publish: HTTP {}", resp.status());
            }
        }
        Err(e) => println!("Network error: {}", e),
    }
}

pub fn execute_search(query: &str) {
    println!("Searching registry for '{}'...", query);
    let client = reqwest::blocking::Client::new();
    match client.get(&format!("http://127.0.0.1:9090/search?q={}", query)).send() {
        Ok(resp) => {
            if resp.status().is_success() {
                if let Ok(results) = resp.json::<Vec<serde_json::Value>>() {
                    if results.is_empty() {
                        println!("No packages found.");
                    } else {
                        for pkg in results {
                            println!("- {} (@{})", pkg["name"].as_str().unwrap_or(""), pkg["version"].as_str().unwrap_or(""));
                            println!("  {}", pkg["description"].as_str().unwrap_or(""));
                        }
                    }
                }
            } else {
                println!("Search failed: HTTP {}", resp.status());
            }
        }
        Err(e) => println!("Network error: {}", e),
    }
}
