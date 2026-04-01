use anyhow::Result;
use colored::*;
use std::path::Path;

use crate::python_env::PythonEnv;
use crate::progress::Progress;

pub fn run() -> Result<()> {
    println!("{}", "\n penguin — initializing project...".bold().cyan());

    // Check if this is a penguin project
    if !is_penguin_project() {
        anyhow::bail!(
            "This doesn't look like a penguin project. \
             Could not find src/app.py or src/main.py"
        );
    }

    println!(
        "{}",
        "\n  [OK] Detected penguin project structure".green()
    );

    // Check Python availability
    let pb = Progress::create_spinner("  Checking Python environment...");
    PythonEnv::check_python_available()?;
    Progress::finish_ok(&pb, "Python environment found");

    let venv_path = Path::new("venv");
    let venv_exists = venv_path.exists();

    if !venv_exists {
        // Create virtual environment
        let pb = Progress::create_spinner("  Creating virtual environment...");
        PythonEnv::create_venv(venv_path)?;
        Progress::finish_ok(&pb, "Virtual environment created");
    } else {
        println!("  {} {}", "Virtual environment:".dimmed(), "already exists".yellow());
    }

    // Install dependencies
    let pb = Progress::create_spinner("  Installing dependencies...");
    if !Path::new("requirements.txt").exists() {
        anyhow::bail!("requirements.txt not found in current directory");
    }
    PythonEnv::install_requirements(Path::new("."))?;
    Progress::finish_ok(&pb, "Dependencies installed");

    println!(
        "{}",
        "\n[OK] Project initialized successfully!".bold().green()
    );

    println!("\n{}", "Next steps:".bold());
    #[cfg(target_os = "windows")]
    {
        println!("  1. venv\\Scripts\\activate");
        println!("  2. python src/main.py");
    }
    #[cfg(not(target_os = "windows"))]
    {
        println!("  1. source venv/bin/activate");
        println!("  2. python src/main.py");
    }

    Ok(())
}

/// Check if current directory is a penguin project
fn is_penguin_project() -> bool {
    Path::new("src/app.py").exists() || Path::new("src/main.py").exists()
}
