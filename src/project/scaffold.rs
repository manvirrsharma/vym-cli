use std::fs;
use std::path::PathBuf;
use std::env;

pub fn new_project(project_type: &str, name: &str) {
    let current_dir = env::current_dir().expect("Could not get current directory");
    let project_dir = current_dir.join(name);

    if project_dir.exists() {
        println!("Error: Directory '{}' already exists.", name);
        return;
    }

    fs::create_dir(&project_dir).expect("Failed to create project directory");
    
    let src_dir = project_dir.join("src");
    fs::create_dir(&src_dir).expect("Failed to create src directory");

    let main_vym = src_dir.join("main.vym");
    
    if project_type == "web-app" {
        fs::create_dir(src_dir.join("controllers")).expect("Failed to create controllers");
        fs::create_dir(src_dir.join("services")).expect("Failed to create services");
        fs::create_dir(src_dir.join("middlewares")).expect("Failed to create middlewares");
        fs::create_dir(src_dir.join("routes")).expect("Failed to create routes");
        fs::write(&main_vym, "import web\n\nfn main() {\n    let app = web.Application()\n    app.get(\"/\", fn(req, res) {\n        res.json({ \"message\": \"Hello World\" })\n    })\n    app.listen(8080)\n}\n").expect("Failed to write main.vym");
    } else if project_type == "api" {
        fs::create_dir(src_dir.join("models")).expect("Failed to create models");
        fs::create_dir(src_dir.join("repositories")).expect("Failed to create repositories");
        fs::create_dir(src_dir.join("migrations")).expect("Failed to create migrations");
        fs::create_dir(src_dir.join("seeders")).expect("Failed to create seeders");
        fs::write(&main_vym, "import db\nimport web\n\nfn main() {\n    let conn = db.connect(\"sqlite://local.db\")\n    let app = web.Application()\n    app.listen(8080)\n}\n").expect("Failed to write main.vym");
    } else if project_type == "wasm-app" {
        fs::write(dir_path.join("index.html"), "<!DOCTYPE html>\n<html>\n<head>\n    <title>Vyauma WASM</title>\n</head>\n<body>\n    <script src=\"dist/app.js\"></script>\n</body>\n</html>\n").expect("Failed to write index.html");
        fs::write(&main_vym, "import js\n\nfn main() {\n    js.console.log(\"Hello from Vyauma WebAssembly!\")\n}\n").expect("Failed to write main.vym");
    } else if project_type == "desktop-app" {
        fs::create_dir(src_dir.join("components")).expect("Failed to create components");
        fs::create_dir(src_dir.join("views")).expect("Failed to create views");
        fs::create_dir(src_dir.join("assets")).expect("Failed to create assets");
        fs::write(&main_vym, "import desktop\n\nfn main() {\n    let app = desktop.Application()\n    let window = app.createWindow(title=\"Vyauma Desktop\")\n    window.show()\n    app.run()\n}\n").expect("Failed to write main.vym");
    } else if project_type == "mobile-app" {
        fs::create_dir(src_dir.join("components")).expect("Failed to create components");
        fs::create_dir(src_dir.join("screens")).expect("Failed to create screens");
        fs::create_dir(src_dir.join("assets")).expect("Failed to create assets");
        fs::write(&main_vym, "import mobile\n\nfn main() {\n    let app = mobile.Application(theme=\"material\", home=HomeScreen())\n    app.run()\n}\n\nstruct HomeScreen {\n    fn build() {\n        return mobile.Text(\"Hello Vyauma Mobile!\")\n    }\n}\n").expect("Failed to write main.vym");
    } else {
        fs::write(&main_vym, "print(\"Hello, Vyauma!\")\n").expect("Failed to write main.vym");
    }

    let vym_toml = project_dir.join("vym.toml");
    let toml_content = format!(
        "[project]\nname = \"{}\"\nversion = \"0.1.0\"\n\n[build]\ntarget = \"native\"\n\n[runtime]\nengine = \"vre\"\n\n[dependencies]\n",
        name
    );
    fs::write(&vym_toml, toml_content).expect("Failed to write vym.toml");

    let gitignore = project_dir.join(".gitignore");
    fs::write(&gitignore, "build/\ndist/\n").expect("Failed to write .gitignore");

    let readme = project_dir.join("README.md");
    fs::write(&readme, format!("# {}\n\nA Vyauma {} project.\n", name, project_type)).expect("Failed to write README.md");

    println!("Successfully scaffolded {} project: {}", project_type, name);
}

pub fn init_project() {
    let current_dir = env::current_dir().expect("Could not get current directory");
    let name = current_dir.file_name().unwrap_or_default().to_string_lossy();
    
    let vym_toml = current_dir.join("vym.toml");
    if vym_toml.exists() {
        println!("Error: vym.toml already exists in this directory.");
        return;
    }

    let toml_content = format!(
        "[project]\nname = \"{}\"\nversion = \"0.1.0\"\n\n[build]\ntarget = \"native\"\n\n[runtime]\nengine = \"vre\"\n\n[dependencies]\n",
        name
    );
    fs::write(&vym_toml, toml_content).expect("Failed to write vym.toml");
    println!("Successfully initialized Vyauma project in current directory.");
}
