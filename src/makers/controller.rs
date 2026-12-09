use super::{Maker, to_pascal_case};
use std::fs;
use std::path::{PathBuf};

pub struct ControllerMaker {
    pub name: String,
    pub package: Option<String>,
    pub app: Option<String>,
}

impl ControllerMaker {
    fn get_target_dir(&self) -> Result<PathBuf, String> {
        let current_dir = std::env::current_dir().map_err(|e| e.to_string())?;
        let root = crate::core::workspace::get_workspace_root().unwrap_or(current_dir.clone());
        
        let mut target = root;
        if let Some(pkg) = &self.package {
            target = target.join("packages").join(pkg);
        } else if let Some(app) = &self.app {
            target = target.join("apps").join(app);
        } else {
            target = current_dir;
        }
        
        Ok(target.join("src").join("controllers"))
    }
}

impl Maker for ControllerMaker {
    fn validate(&self) -> Result<(), String> {
        let target_dir = self.get_target_dir()?;
        let class_name = format!("{}Controller", to_pascal_case(&self.name));
        let file_path = target_dir.join(format!("{}.ts", class_name));
        
        if file_path.exists() {
            return Err(format!("Controller '{}' already exists at {:?}", class_name, file_path));
        }
        Ok(())
    }

    fn generate(&self) -> Result<(), String> {
        let target_dir = self.get_target_dir()?;
        fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
        
        let class_name = format!("{}Controller", to_pascal_case(&self.name));
        let file_path = target_dir.join(format!("{}.ts", class_name));
        
        let content = format!(r#"import {{ Controller, Get, Post }} from '@vyauma/core';

@Controller('/{}')
export class {} {{
    constructor() {{}}

    @Get()
    async findAll() {{
        return [];
    }}

    @Post()
    async create() {{
        return {{}};
    }}
}}
"#, self.name.to_lowercase(), class_name);

        fs::write(file_path, content).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn register(&self) -> Result<(), String> {
        let target_dir = self.get_target_dir()?;
        let class_name = format!("{}Controller", to_pascal_case(&self.name));
        let index_path = target_dir.join("index.ts");
        
        let export_stmt = format!("export * from './{}';\n", class_name);
        
        if index_path.exists() {
            let existing = fs::read_to_string(&index_path).unwrap_or_default();
            if !existing.contains(export_stmt.trim()) {
                let new_content = existing + &export_stmt;
                fs::write(index_path, new_content).map_err(|e| e.to_string())?;
            }
        } else {
            fs::write(index_path, export_stmt).map_err(|e| e.to_string())?;
        }
        
        Ok(())
    }

    fn rollback(&self) -> Result<(), String> {
        let target_dir = self.get_target_dir()?;
        let class_name = format!("{}Controller", to_pascal_case(&self.name));
        let file_path = target_dir.join(format!("{}.ts", class_name));
        
        if file_path.exists() {
            fs::remove_file(file_path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
