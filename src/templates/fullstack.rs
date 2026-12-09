use crate::templates::Template;
use std::error::Error;
use std::path::Path;
use std::fs;
use colored::*;

pub struct FullstackTemplate;

impl Template for FullstackTemplate {
    fn generate(&self, project_path: &Path) -> Result<(), Box<dyn Error>> {
        fs::create_dir_all(project_path)?;
        fs::write(project_path.join("README.md"), "# Fullstack Project\n")?;
        println!("{} Created Fullstack project", "✔".green());
        Ok(())
    }
}
