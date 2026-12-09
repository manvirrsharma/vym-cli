use std::process::Command;

pub fn check_health() {
    println!("Running workspace doctor...\n");
    
    check_tool("Rust", "rustc", &["--version"]);
    check_tool("Cargo", "cargo", &["--version"]);
    check_tool("Node.js", "node", &["--version"]);
    check_tool("pnpm", "pnpm", &["--version"]);
    check_tool("Python", "python", &["--version"]);
    check_tool("Git", "git", &["--version"]);
}

fn check_tool(name: &str, cmd: &str, args: &[&str]) {
    match Command::new(cmd).args(args).output() {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
            // Fallback for tools that write to stderr (like some python versions)
            let version = if version.is_empty() {
                String::from_utf8_lossy(&output.stderr).trim().to_string()
            } else {
                version
            };
            println!("[\u{2713}] {} found: {}", name, version);
        }
        Ok(_) | Err(_) => {
            println!("[\u{2717}] {} not found or error executing '{}'", name, cmd);
        }
    }
}
