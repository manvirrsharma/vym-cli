use std::process::{Command, Stdio};
use std::path::Path;

pub fn execute_binary(binary_path: &Path, args: &[String]) {
    if !binary_path.exists() {
        eprintln!("Error: Target executable not found at {}", binary_path.display());
        eprintln!("Did you forget to build the underlying Vyauma toolchain?");
        std::process::exit(1);
    }

    let mut cmd = Command::new(binary_path);
    cmd.args(args);
    cmd.stdin(Stdio::inherit())
       .stdout(Stdio::inherit())
       .stderr(Stdio::inherit());

    match cmd.status() {
        Ok(status) => {
            std::process::exit(status.code().unwrap_or(1));
        }
        Err(e) => {
            eprintln!("Failed to execute process: {}", e);
            std::process::exit(1);
        }
    }
}
