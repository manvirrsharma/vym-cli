use crate::templates::Template;
use std::error::Error;
use std::path::Path;
use std::fs;
use colored::*;

pub struct OperllyTemplate;

impl Template for OperllyTemplate {
    fn generate(&self, project_path: &Path) -> Result<(), Box<dyn Error>> {
        let dirs = vec![
            "apps/api",
            "packages/auth",
            "packages/shared",
            "packages/database",
            "packages/notifications",
            "packages/users",
            "packages/roles",
            "packages/permissions",
            "docs",
            "docker",
            "scripts",
            "tests",
        ];

        for dir in &dirs {
            fs::create_dir_all(project_path.join(dir))?;
        }

        let toml_content = r#"[workspace]
name = "operlly"
packages = [
    "packages/auth",
    "packages/shared",
    "packages/database",
    "packages/notifications",
    "packages/users",
    "packages/roles",
    "packages/permissions"
]
"#;
        fs::write(project_path.join("vym.toml"), toml_content)?;
        fs::write(project_path.join("README.md"), "# Operlly\n\nGenerated with `vym new operlly`\n")?;

        println!("{} Created apps/api", "✔".green());
        println!("{} Created package: auth", "✔".green());
        println!("{} Created package: shared", "✔".green());
        println!("{} Created package: database", "✔".green());
        println!("{} Created package: notifications", "✔".green());
        println!("{} Created package: users", "✔".green());
        println!("{} Created package: roles", "✔".green());
        println!("{} Created package: permissions", "✔".green());

        Ok(())
    }
}
