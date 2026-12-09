use clap::Args;
use colored::*;
use std::error::Error;
use std::fs;
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Args, Debug)]
pub struct StatusArgs {}

struct ProductEntry {
    id: String,
    name: String,
    ports: Vec<u16>,
}

fn find_products_yaml() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("./platform/products.yaml"),
        PathBuf::from("../platform/products.yaml"),
        PathBuf::from("E:\\Vyauma\\platform\\products.yaml"),
    ];
    candidates.into_iter().find(|p| p.exists())
}

fn parse_products_yaml(content: &str) -> Vec<ProductEntry> {
    let mut products = Vec::new();
    let mut current: Option<ProductEntry> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.starts_with("- id:") {
            if let Some(p) = current.take() {
                products.push(p);
            }
            let id = line.trim_start_matches("- id:").trim().to_string();
            current = Some(ProductEntry {
                name: id.clone(),
                id,
                ports: Vec::new(),
            });
        } else if let Some(ref mut p) = current {
            if line.starts_with("name:") {
                p.name = line
                    .trim_start_matches("name:")
                    .trim()
                    .trim_matches('"')
                    .to_string();
            } else if line.starts_with("ports:") {
                let rest = line.trim_start_matches("ports:").trim();
                let inner = rest.trim_start_matches('[').trim_end_matches(']');
                for part in inner.split(',') {
                    if let Ok(port) = part.trim().parse::<u16>() {
                        p.ports.push(port);
                    }
                }
            }
        }
    }
    if let Some(p) = current {
        products.push(p);
    }
    products
}

pub fn execute(_args: StatusArgs) -> Result<(), Box<dyn Error>> {
    let yaml_path = find_products_yaml()
        .ok_or("Could not locate platform/products.yaml in workspace.")?;
    let content = fs::read_to_string(&yaml_path)?;
    let products = parse_products_yaml(&content);

    println!(
        "{} ({})",
        "Vyauma Ecosystem Service Status".bold().cyan(),
        yaml_path.display()
    );
    println!("{}", "--------------------------------------------------".dimmed());

    for product in products {
        if matches!(
            product.id.as_str(),
            "selectx" | "internaka" | "ovrou" | "operlly"
        ) {
            continue;
        }
        if product.ports.is_empty() {
            println!("  {:<26} {:<8} [{}]", product.name, "-", "NO PORT".dimmed());
            continue;
        }
        for port in product.ports {
            let addr = format!("127.0.0.1:{}", port);
            let online = addr
                .parse()
                .ok()
                .and_then(|sock| TcpStream::connect_timeout(&sock, Duration::from_millis(250)).ok())
                .is_some();
            let badge = if online {
                "ONLINE".green().bold()
            } else {
                "OFFLINE".red()
            };
            println!("  {:<26} :{:<7} [{}]", product.name, port, badge);
        }
    }
    Ok(())
}
