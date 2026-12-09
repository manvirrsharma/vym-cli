pub mod app;
pub mod package;
pub mod module;
pub mod workspace;

pub trait Generator {
    fn validate(&self) -> Result<(), String>;
    fn generate(&self) -> Result<(), String>;
    fn register(&self) -> Result<(), String>;
    fn rollback(&self) -> Result<(), String>;
}
