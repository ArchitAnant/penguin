use anyhow::Result;
use colored::*;
use dialoguer::{Select, theme::ColorfulTheme};
use std::path::Path;

use crate::scaffolder::{ScaffoldContext, Scaffolder};
use crate::dependencies::DependencyManager;
use crate::python_env::PythonEnv;
use crate::progress::Progress;

const TEMPLATES: &[&str] = &["minimal", "multi-model", "async-heavy"];
const FRAMEWORKS: &[&str] = &["torch", "onnx", "tflite"];

pub fn run(
    name: String,
    template: Option<String>,
    framework: Option<String>,
    no_setup: bool,
) -> Result<()> {
    println!(
        "{}",
        format!("\n penguin — creating project: {}", name)
            .bold()
            .cyan()
    );

    // Validate project name
    if !is_valid_project_name(&name) {
        anyhow::bail!("Invalid project name: '{}'. Use alphanumeric characters and underscores.", name);
    }

    // Check if project already exists
    if Path::new(&name).exists() {
        anyhow::bail!("Directory '{}' already exists", name);
    }

    // Resolve template — prompt if not passed
    let template = match template {
        Some(t) => {
            if !TEMPLATES.contains(&t.as_str()) {
                anyhow::bail!("Unknown template: '{}'. Available: {:?}", t, TEMPLATES);
            }
            t
        }
        None => {
            let selection = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Pick a template")
                .items(TEMPLATES)
                .default(0)
                .interact()?;
            TEMPLATES[selection].to_string()
        }
    };

    // Resolve framework — prompt if not passed
    let framework = match framework {
        Some(f) => {
            if !FRAMEWORKS.contains(&f.as_str()) {
                anyhow::bail!("Unknown framework: '{}'. Available: {:?}", f, FRAMEWORKS);
            }
            f
        }
        None => {
            let selection = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Pick an ML framework")
                .items(FRAMEWORKS)
                .default(0)
                .interact()?;
            FRAMEWORKS[selection].to_string()
        }
    };

    println!(
        "\n  {} {}",
        "Template:".dimmed(),
        template.green()
    );
    println!("  {} {}", "Framework:".dimmed(), framework.green());
    if no_setup {
        println!("  {} {}", "Setup:".dimmed(), "skipped (--no-setup)".yellow());
    }

    println!("\n{}", "  Scaffolding project...".yellow());

    // Scaffold files
    let pb = Progress::create_spinner("  Rendering templates...");
    let scaffold_context = ScaffoldContext::new(name.clone(), template.clone(), framework.clone());
    let scaffolder = Scaffolder::new()?;
    scaffolder.scaffold_project(Path::new(&name), &scaffold_context)?;
    Progress::finish_ok(&pb, "Templates rendered");

    // Modify requirements for framework
    let pb = Progress::create_spinner("  Updating dependencies...");
    let dep_manager = DependencyManager::new();
    let deps = dep_manager.get_dependencies(&framework)?;
    let requirements_content = deps.join("\n");
    std::fs::write(
        Path::new(&name).join("requirements.txt"),
        requirements_content,
    )?;
    Progress::finish_ok(&pb, "Dependencies updated");

    if !no_setup {
        // Check Python availability
        let pb = Progress::create_spinner("  Checking Python environment...");
        PythonEnv::check_python_available()?;
        Progress::finish_ok(&pb, "Python environment found");

        // Create virtual environment
        let pb = Progress::create_spinner("  Creating virtual environment...");
        let venv_path = Path::new(&name).join("venv");
        PythonEnv::create_venv(&venv_path)?;
        Progress::finish_ok(&pb, "Virtual environment created");

        // Install dependencies
        let pb = Progress::create_spinner("  Installing dependencies (this may take a minute)...");
        PythonEnv::install_requirements(Path::new(&name))?;
        Progress::finish_ok(&pb, "Dependencies installed");
    }

    // Success message
    println!(
        "\n{}",
        format!("[OK] Project '{}' created successfully!", name)
            .bold()
            .green()
    );

    // Print next steps
    println!("\n{}", "Next steps:".bold());
    println!("  1. cd {}", name);

    if no_setup {
        println!("  2. python -m venv venv");
        println!("  3. source venv/bin/activate  # On Windows: venv\\Scripts\\activate");
        println!("  4. pip install -r requirements.txt");
        println!("  5. python src/main.py");
    } else {
        #[cfg(target_os = "windows")]
        {
            println!("  2. venv\\Scripts\\activate");
            println!("  3. python src/main.py");
        }
        #[cfg(not(target_os = "windows"))]
        {
            println!("  2. source venv/bin/activate");
            println!("  3. python src/main.py");
        }
    }

    println!("\n{}", "Documentation:".bold());
    println!("  - API docs: http://localhost:8000/docs");
    println!("  - Edit: {}/src/app.py", name);

    Ok(())
}

/// Validate project name
fn is_valid_project_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    // Check for valid Python package name characters
    name.chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_project_names() {
        assert!(is_valid_project_name("my_project"));
        assert!(is_valid_project_name("my-project"));
        assert!(is_valid_project_name("MyProject"));
        assert!(is_valid_project_name("project123"));
    }

    #[test]
    fn test_invalid_project_names() {
        assert!(!is_valid_project_name(""));
        assert!(!is_valid_project_name("my project"));
        assert!(!is_valid_project_name("my.project"));
        assert!(!is_valid_project_name("my@project"));
    }
}
