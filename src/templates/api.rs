use crate::templates::Template;
use std::error::Error;
use std::path::Path;
use std::fs;
use colored::*;

pub struct ApiTemplate;

impl Template for ApiTemplate {
    fn generate(&self, project_path: &Path) -> Result<(), Box<dyn Error>> {
        fs::create_dir_all(project_path)?;
        fs::write(project_path.join("README.md"), "# Api Project\n")?;
        println!("{} Created Api project", "✔".green());
        Ok(())
    }
}
