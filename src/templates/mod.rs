use std::error::Error;
use std::path::Path;

pub mod api;
pub mod web;
pub mod mobile;
pub mod desktop;
pub mod workspace;
pub mod package;
pub mod library;
pub mod fullstack;
pub mod operlly;

pub trait Template {
    fn generate(&self, project_path: &Path) -> Result<(), Box<dyn Error>>;
}

pub fn get_template(name: &str) -> Option<Box<dyn Template>> {
    match name {
        "api" => Some(Box::new(api::ApiTemplate)),
        "web" => Some(Box::new(web::WebTemplate)),
        "mobile" => Some(Box::new(mobile::MobileTemplate)),
        "desktop" => Some(Box::new(desktop::DesktopTemplate)),
        "workspace" => Some(Box::new(workspace::WorkspaceTemplate)),
        "package" => Some(Box::new(package::PackageTemplate)),
        "library" => Some(Box::new(library::LibraryTemplate)),
        "fullstack" => Some(Box::new(fullstack::FullstackTemplate)),
        "operlly" => Some(Box::new(operlly::OperllyTemplate)),
        _ => None,
    }
}
