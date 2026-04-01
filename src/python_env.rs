use anyhow::{Context, Result};
use std::path::Path;
use std::process::Command;

/// Handles Python virtual environment creation and dependency installation
pub struct PythonEnv;

impl PythonEnv {
    /// Create a virtual environment at the specified path
    pub fn create_venv(venv_path: &Path) -> Result<()> {
        let status = Command::new("python3")
            .args(&["-m", "venv"])
            .arg(venv_path)
            .status()
            .context("Failed to execute 'python3 -m venv' command")?;

        if !status.success() {
            anyhow::bail!("Failed to create virtual environment at {:?}", venv_path);
        }

        Ok(())
    }

    /// Activate venv and install requirements
    pub fn install_requirements(project_path: &Path) -> Result<()> {
        let venv_path = project_path.join("venv");

        // Determine pip executable path based on OS
        #[cfg(target_os = "windows")]
        let pip_cmd = venv_path.join("Scripts").join("pip.exe");

        #[cfg(not(target_os = "windows"))]
        let pip_cmd = venv_path.join("bin").join("pip");

        let requirements_path = project_path.join("requirements.txt");

        let status = Command::new(&pip_cmd)
            .args(&["install", "-r"])
            .arg(&requirements_path)
            .status()
            .context(format!(
                "Failed to run pip install at {:?}",
                pip_cmd
            ))?;

        if !status.success() {
            anyhow::bail!(
                "Failed to install requirements from {:?}",
                requirements_path
            );
        }

        Ok(())
    }

    /// Check if Python 3 is available
    pub fn check_python_available() -> Result<()> {
        let output = Command::new("python3")
            .arg("--version")
            .output()
            .context("Python 3 not found. Please install Python 3.8 or later.")?;

        if !output.status.success() {
            anyhow::bail!("Python 3 is not properly installed");
        }

        Ok(())
    }

    /// Get the path to the Python executable in the venv
    #[cfg(target_os = "windows")]
    pub fn get_python_executable(venv_path: &Path) -> std::path::PathBuf {
        venv_path.join("Scripts").join("python.exe")
    }

    #[cfg(not(target_os = "windows"))]
    pub fn get_python_executable(venv_path: &Path) -> std::path::PathBuf {
        venv_path.join("bin").join("python")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_python_available() {
        let result = PythonEnv::check_python_available();
        // This will pass if python3 is available, which is typical in CI
        println!("Python check result: {:?}", result);
    }

    #[test]
    #[cfg(not(target_os = "windows"))]
    fn test_get_python_executable() {
        let venv_path = Path::new("/tmp/venv");
        let python_exe = PythonEnv::get_python_executable(venv_path);
        assert!(python_exe.ends_with("bin/python"));
    }
}
