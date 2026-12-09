use super::Generator;
use std::fs;

pub struct ModuleGenerator {
    pub name: String,
}

impl Generator for ModuleGenerator {
    fn validate(&self) -> Result<(), String> {
        let current_dir = std::env::current_dir().map_err(|e| e.to_string())?;
        let mod_dir = current_dir.join("src").join("modules").join(&self.name);
        
        if mod_dir.exists() {
            return Err(format!("Module '{}' already exists at {:?}.", self.name, mod_dir));
        }
        Ok(())
    }

    fn generate(&self) -> Result<(), String> {
        let current_dir = std::env::current_dir().map_err(|e| e.to_string())?;
        let mod_dir = current_dir.join("src").join("modules").join(&self.name);

        fs::create_dir_all(&mod_dir).map_err(|e| e.to_string())?;

        fs::write(mod_dir.join("controller.ts"), "// Controller\n").map_err(|e| e.to_string())?;
        fs::write(mod_dir.join("service.ts"), "// Service\n").map_err(|e| e.to_string())?;
        fs::write(mod_dir.join("routes.ts"), "// Routes\n").map_err(|e| e.to_string())?;
        fs::write(mod_dir.join("dto.ts"), "// DTO\n").map_err(|e| e.to_string())?;
        fs::write(mod_dir.join("events.ts"), "// Events\n").map_err(|e| e.to_string())?;
        fs::write(mod_dir.join("validators.ts"), "// Validators\n").map_err(|e| e.to_string())?;

        let readme = format!("# Module: {}\n", self.name);
        fs::write(mod_dir.join("README.md"), readme).map_err(|e| e.to_string())?;
        
        Ok(())
    }

    fn register(&self) -> Result<(), String> {
        // Modules are auto-registered by file structure in the internal framework
        Ok(())
    }

    fn rollback(&self) -> Result<(), String> {
        let current_dir = std::env::current_dir().map_err(|e| e.to_string())?;
        let mod_dir = current_dir.join("src").join("modules").join(&self.name);
        if mod_dir.exists() {
            fs::remove_dir_all(mod_dir).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
