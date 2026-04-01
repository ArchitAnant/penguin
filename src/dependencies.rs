use anyhow::Result;
use std::collections::HashMap;

/// Framework-specific dependency mappings
pub struct DependencyManager {
    framework_deps: HashMap<String, Vec<String>>,
}

impl DependencyManager {
    /// Create a new dependency manager
    pub fn new() -> Self {
        let mut framework_deps = HashMap::new();

        // Base dependencies (latest stable, FastAPI + Pydantic v2 ecosystem)
        let base_deps = vec![
            "fastapi==0.135.1",
            "uvicorn[standard]==0.42.0",
            "pydantic==2.12.5",
            "pydantic-settings==2.13.1",
            "python-dotenv==1.2.2",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();

        // PyTorch framework dependencies
        let mut torch_deps = base_deps.clone();
        torch_deps.extend(
            vec![
                "torch==2.11.0",
                "torchvision==0.26.0",
                "numpy==2.4.4",
            ]
            .iter()
            .map(|s| s.to_string()),
        );
        framework_deps.insert("torch".to_string(), torch_deps);

        // ONNX framework dependencies
        let mut onnx_deps = base_deps.clone();
        onnx_deps.extend(
            vec![
                "onnx==1.21.0",
                "onnxruntime==1.24.4",
                "numpy==2.4.4",
            ]
            .iter()
            .map(|s| s.to_string()),
        );
        framework_deps.insert("onnx".to_string(), onnx_deps);

        // TensorFlow Lite dependencies
        let mut tflite_deps = base_deps.clone();
        tflite_deps.extend(
            vec![
                "tensorflow==2.21.0",
                "numpy==2.4.4",
            ]
            .iter()
            .map(|s| s.to_string()),
        );
        framework_deps.insert("tflite".to_string(), tflite_deps);

        // Async-heavy dependencies (queue-based inference)
        let mut async_deps = base_deps.clone();
        async_deps.extend(
            vec![
                "redis==7.4.0",
                "celery==5.6.2",
            ]
            .iter()
            .map(|s| s.to_string()),
        );
        framework_deps.insert("async".to_string(), async_deps);

        DependencyManager { framework_deps }
    }

    /// Get dependencies for a framework
    pub fn get_dependencies(&self, framework: &str) -> Result<Vec<String>> {
        match self.framework_deps.get(framework) {
            Some(deps) => Ok(deps.clone()),
            None => anyhow::bail!("Unknown framework: {}", framework),
        }
    }

    /// Get base dependencies (common to all templates)
    pub fn get_base_dependencies(&self) -> Vec<String> {
        vec![
            "fastapi==0.135.1",
            "uvicorn[standard]==0.42.0",
            "pydantic==2.12.5",
            "pydantic-settings==2.13.1",
            "python-dotenv==1.2.2",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }

    /// Modify requirements.txt content for a specific framework
    pub fn modify_requirements_for_framework(
        &self,
        _current_requirements: &str,
        framework: &str,
    ) -> Result<String> {
        let deps = self.get_dependencies(framework)?;
        Ok(deps.join("\n"))
    }
}

impl Default for DependencyManager {
    fn default() -> Self {
        Self::new()
    }
}