use crate::templates::Template;
use std::error::Error;
use std::path::Path;
use std::fs;
use colored::*;

pub struct DesktopTemplate;

impl Template for DesktopTemplate {
    fn generate(&self, project_path: &Path) -> Result<(), Box<dyn Error>> {
        fs::create_dir_all(project_path)?;
        fs::write(project_path.join("README.md"), "# Desktop Project\n")?;
        println!("{} Created Desktop project", "✔".green());
        Ok(())
    }
}
