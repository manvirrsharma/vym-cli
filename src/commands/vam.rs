use clap::{Args, Subcommand};
use colored::*;
use serde_json::Value;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Args, Debug)]
pub struct VamArgs {
    #[command(subcommand)]
    pub action: VamAction,
}

#[derive(Subcommand, Debug)]
pub enum VamAction {
    /// Install a VAM package or service into the current project
    Install {
        /// Name of the VAM package or service (e.g. auth, vam-auth, kernel, workflow-engine)
        app: String,
    },
    /// Remove an installed VAM package or service from the current project
    Remove {
        /// Name of the installed VAM app/service
        app: String,
    },
    /// List available VAM packages and services
    List,
    /// Start VAM Docker services
    Start,
    /// Stop VAM Docker services
    Stop,
    /// Restart VAM Docker services (all, or a specific container)
    Restart {
        /// Optional container name (e.g. vyauma-vam-api)
        service: Option<String>,
    },
    /// Show status of VAM Docker services
    Status,
    /// Tail logs from a VAM Docker service
    Logs {
        /// Container name (defaults to vyauma-vam-api)
        #[arg(default_value = "vyauma-vam-api")]
        service: String,
        /// Number of lines to show
        #[arg(long, default_value_t = 100)]
        tail: u32,
    },
}

const VAM_CONTAINERS: &[&str] = &[
    "vyauma-vam-api",
    "vyauma-vam-marketplace",
    "vyauma-vam-workflows",
    "vyauma-vam-social",
];

fn find_vam_root() -> PathBuf {
    if let Ok(custom) = std::env::var("VAM_ROOT_DIR") {
        let p = PathBuf::from(custom);
        if p.exists() {
            return p;
        }
    }
    let candidates = [
        PathBuf::from("./Vam"),
        PathBuf::from("../Vam"),
        PathBuf::from("E:\\Vyauma\\Vam"),
    ];
    for c in candidates {
        if c.exists() {
            return c;
        }
    }
    PathBuf::from("E:\\Vyauma\\Vam")
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<usize> {
    fs::create_dir_all(dst)?;
    let mut count = 0;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if matches!(
            name_str.as_ref(),
            "node_modules" | ".git" | "dist" | ".next" | ".turbo" | "target"
        ) {
            continue;
        }
        let src_path = entry.path();
        let dst_path = dst.join(&name);
        if src_path.is_dir() {
            count += copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
            count += 1;
        }
    }
    Ok(count)
}

fn list_subdirs(dir: &Path) -> Vec<String> {
    if !dir.exists() {
        return Vec::new();
    }
    let mut entries: Vec<String> = fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    entries.sort();
    entries
}

fn resolve_vam_source(vam_root: &Path, name: &str) -> Option<PathBuf> {
    let packages_dir = vam_root.join("packages");
    let services_dir = vam_root.join("services");
    let candidates = [
        packages_dir.join(name),
        packages_dir.join(format!("vam-{}", name)),
        services_dir.join(name),
    ];
    candidates.into_iter().find(|p| p.exists() && p.is_dir())
}

fn wire_package_json(app_name: &str, target_dir: &Path) -> Result<bool, Box<dyn Error>> {
    let pkg_path = Path::new("package.json");
    if !pkg_path.exists() {
        return Ok(false);
    }
    let raw = fs::read_to_string(pkg_path)?;
    let mut json: Value = serde_json::from_str(&raw)?;
    let pkg_key = format!("@vam/{}", app_name.trim_start_matches("vam-"));
    let dep_val = format!("file:{}", target_dir.display().to_string().replace('\\', "/"));

    if let Some(obj) = json.as_object_mut() {
        let deps = obj
            .entry("dependencies")
            .or_insert_with(|| Value::Object(serde_json::Map::new()));
        if let Some(deps_obj) = deps.as_object_mut() {
            deps_obj.insert(pkg_key, Value::String(dep_val));
        }
    }
    fs::write(pkg_path, serde_json::to_string_pretty(&json)? + "\n")?;
    Ok(true)
}

fn run_docker(args: &[&str]) -> Result<(), Box<dyn Error>> {
    let status = Command::new("docker").args(args).status()?;
    if !status.success() {
        return Err(format!("docker {:?} exited with {}", args, status).into());
    }
    Ok(())
}

pub fn execute(args: VamArgs) -> Result<(), Box<dyn Error>> {
    let vam_root = find_vam_root();

    match args.action {
        VamAction::List => {
            println!("{} ({})", "VAM Packages".bold().cyan(), vam_root.join("packages").display());
            for name in list_subdirs(&vam_root.join("packages")) {
                println!("  • {}", name.green());
            }
            println!("\n{} ({})", "VAM Services".bold().cyan(), vam_root.join("services").display());
            for name in list_subdirs(&vam_root.join("services")) {
                println!("  • {}", name.cyan());
            }
        }
        VamAction::Install { app } => {
            println!("{} Resolving VAM module '{}'...", "→".cyan(), app.bold());
            let source_dir = resolve_vam_source(&vam_root, &app).ok_or_else(|| {
                format!("VAM package or service '{}' not found in {}", app, vam_root.display())
            })?;

            let app_name = source_dir
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or(app.clone());
            let target_dir = Path::new(".vam").join("apps").join(&app_name);

            let copied = copy_dir_recursive(&source_dir, &target_dir)?;
            let manifest = format!(
                "{{\n  \"name\": \"{}\",\n  \"version\": \"3.0.0\",\n  \"source\": \"{}\"\n}}\n",
                app_name,
                source_dir.display().to_string().replace('\\', "\\\\")
            );
            fs::write(target_dir.join("vam.manifest.json"), manifest)?;

            let wired = wire_package_json(&app_name, &target_dir).unwrap_or(false);
            println!(
                "{} Installed VAM module '{}' ({} files) into {}",
                "✔".green(),
                app_name.bold(),
                copied,
                target_dir.display()
            );
            if wired {
                println!("{} Wired dependency into package.json", "✔".green());
            }
        }
        VamAction::Remove { app } => {
            let target_dir = Path::new(".vam").join("apps").join(&app);
            let prefixed_dir = Path::new(".vam").join("apps").join(format!("vam-{}", app));
            let dir = if target_dir.exists() {
                target_dir
            } else if prefixed_dir.exists() {
                prefixed_dir
            } else {
                return Err(format!("Installed VAM module '{}' not found in .vam/apps", app).into());
            };
            fs::remove_dir_all(&dir)?;
            println!("{} Removed {}", "✔".green(), dir.display());
        }
        VamAction::Start => {
            println!("{} Starting VAM Docker services...", "→".cyan());
            let mut cmd_args = vec!["start"];
            cmd_args.extend_from_slice(VAM_CONTAINERS);
            run_docker(&cmd_args)?;
            println!("{} VAM services started.", "✔".green());
        }
        VamAction::Stop => {
            println!("{} Stopping VAM Docker services...", "→".cyan());
            let mut cmd_args = vec!["stop"];
            cmd_args.extend_from_slice(VAM_CONTAINERS);
            run_docker(&cmd_args)?;
            println!("{} VAM services stopped.", "✔".green());
        }
        VamAction::Restart { service } => {
            if let Some(svc) = service {
                println!("{} Restarting {}...", "→".cyan(), svc);
                run_docker(&["restart", &svc])?;
            } else {
                println!("{} Restarting all VAM Docker services...", "→".cyan());
                let mut cmd_args = vec!["restart"];
                cmd_args.extend_from_slice(VAM_CONTAINERS);
                run_docker(&cmd_args)?;
            }
            println!("{} Restart complete.", "✔".green());
        }
        VamAction::Status => {
            run_docker(&["ps", "-a", "--filter", "name=vyauma-vam"])?;
        }
        VamAction::Logs { service, tail } => {
            let tail_str = tail.to_string();
            run_docker(&["logs", "--tail", &tail_str, &service])?;
        }
    }
    Ok(())
}
