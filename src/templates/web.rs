use crate::templates::Template;
use std::error::Error;
use std::path::Path;
use std::fs;
use colored::*;

pub struct WebTemplate;

impl Template for WebTemplate {
    fn generate(&self, project_path: &Path) -> Result<(), Box<dyn Error>> {
        fs::create_dir_all(project_path)?;
        fs::write(project_path.join("README.md"), "# Web Project\n")?;
        println!("{} Created Web project", "✔".green());
        Ok(())
    }
}
