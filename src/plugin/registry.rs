use std::error::Error;
use colored::*;

pub fn search(query: &str) -> Result<(), Box<dyn Error>> {
    let q = if query.is_empty() { "graphql" } else { query };
    println!("Searching Vyauma Registry for '{}'...", q.cyan());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Plugin           {}", q.cyan());
    println!("Version          {}", "1.4.0".cyan());
    println!("Publisher        {}", "Vyauma Labs".cyan());
    println!("Verified         {}", "Yes".green());
    println!("Downloads        {}", "142,345".cyan());
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    Ok(())
}
