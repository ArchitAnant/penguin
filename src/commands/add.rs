use anyhow::{Context, Result};
use colored::*;
use std::fs;
use std::path::Path;

pub fn run(name: String) -> Result<()> {
    println!(
        "{}",
        format!("\n penguin — adding model: {}", name)
            .bold()
            .cyan()
    );

    // Validate model name
    if !is_valid_model_name(&name) {
        anyhow::bail!("Invalid model name: '{}'. Use alphanumeric characters and underscores.", name);
    }

    // Check if we're in a penguin project
    if !Path::new("src/app.py").exists() {
        anyhow::bail!("Not a penguin project! src/app.py not found. Run this command from the project root.");
    }

    // Look for models directory
    let models_dir = Path::new("src/models");
    if !models_dir.exists() {
        fs::create_dir_all(models_dir)
            .context("Failed to create src/models directory")?;
    }

    // Create model directory
    let model_dir = models_dir.join(&name);
    if model_dir.exists() {
        anyhow::bail!(
            "Model '{}' already exists at {:?}",
            name,
            model_dir
        );
    }

    fs::create_dir_all(&model_dir)
        .context(format!("Failed to create model directory: {:?}", model_dir))?;

    // Create inference.py
    let cap_name = capitalize(&name);
    let inference_content = format!(
        r#"""
{} - {} Model Inference
Product-specific inference implementation.
"""
import logging

logger = logging.getLogger(__name__)


class {}Model:
    """Inference wrapper for the {} model."""
    
    def __init__(self):
        """Initialize the model."""
        logger.info("Loading {} model...")
        self.model = None
        self._load_model()
    
    def _load_model(self):
        """Load model from disk or initialize it."""
        # TODO: Implement actual model loading
        logger.info("Model loaded successfully")
    
    def predict(self, input_data):
        """
        Run inference on input data.
        
        Args:
            input_data: Input data for inference
            
        Returns:
            Prediction results
        """
        if self.model is None:
            raise RuntimeError("Model not loaded")
        
        # TODO: Implement actual inference
        return {{
            "input": input_data,
            "prediction": "sample_output",
            "confidence": 0.95
        }}
"#,
        capitalize(&name),
        &name,
        &cap_name,
        &cap_name,
        &name
    );

    fs::write(model_dir.join("inference.py"), inference_content)
        .context("Failed to write inference.py")?;

    // Create utils.py
    let utils_content = format!(
        r#"""
{} - {} Model Utilities
Utility functions for the {} model.
"""
import logging

logger = logging.getLogger(__name__)


def preprocess(raw_input):
    """
    Preprocess input data before inference.
    
    Args:
        raw_input: Raw input data
        
    Returns:
        Preprocessed data ready for model inference
    """
    # TODO: Implement preprocessing logic
    return raw_input


def postprocess(raw_output):
    """
    Postprocess model output for API response.
    
    Args:
        raw_output: Raw output from model
        
    Returns:
        Postprocessed output for API response
    """
    # TODO: Implement postprocessing logic
    return raw_output
"#,
        capitalize(&name),
        &name,
        &name
    );

    fs::write(model_dir.join("utils.py"), utils_content)
        .context("Failed to write utils.py")?;

    // Create __init__.py
    fs::write(model_dir.join("__init__.py"), "")
        .context("Failed to write __init__.py")?;

    println!(
        "{}",
        format!("\n[OK] Model '{}' added successfully!", name)
            .bold()
            .green()
    );

    println!("\n{}", "Next steps:".bold());
    println!("  1. Edit src/models/{}/inference.py to implement your model logic", name);
    println!(
        "  2. Update src/app.py or routes to register the new model"
    );
    println!(
        "  3. Add any dependencies to requirements.txt if needed"
    );

    Ok(())
}

/// Validate model name
fn is_valid_model_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    name.chars()
        .all(|c| c.is_alphanumeric() || c == '_')
}

/// Capitalize first letter of a string
fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_model_names() {
        assert!(is_valid_model_name("yolo"));
        assert!(is_valid_model_name("object_detector"));
        assert!(is_valid_model_name("model_v2"));
    }

    #[test]
    fn test_invalid_model_names() {
        assert!(!is_valid_model_name(""));
        assert!(!is_valid_model_name("my-model"));
        assert!(!is_valid_model_name("my.model"));
    }
}
