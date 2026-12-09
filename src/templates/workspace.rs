use crate::templates::Template;
use std::error::Error;
use std::path::Path;
use std::fs;
use colored::*;

pub struct WorkspaceTemplate;

impl Template for WorkspaceTemplate {
    fn generate(&self, project_path: &Path) -> Result<(), Box<dyn Error>> {
        fs::create_dir_all(project_path)?;
        fs::create_dir_all(project_path.join("apps"))?;
        fs::create_dir_all(project_path.join("packages"))?;
        fs::create_dir_all(project_path.join("docs"))?;
        fs::create_dir_all(project_path.join("scripts"))?;
        fs::create_dir_all(project_path.join(".vym"))?;

        fs::write(
            project_path.join("vym.toml"),
            "[workspace]\nname = \"my-workspace\"\npackages = []\n"
        )?;

        fs::write(
            project_path.join("README.md"),
            "# Workspace\n\nGenerated with `vym new`\n"
        )?;

        fs::write(project_path.join(".gitignore"), "node_modules/\ntarget/\n.env\n")?;
        fs::write(project_path.join(".editorconfig"), "root = true\n\n[*]\nindent_style = space\nindent_size = 2\n")?;

        println!("{} Created workspace layout", "✔".green());
        Ok(())
    }
}
