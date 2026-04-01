use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

/// Progress bar wrapper for UX improvements
pub struct Progress;

impl Progress {
    /// Create a progress bar for a task
    pub fn create_spinner(message: &str) -> ProgressBar {
        let pb = ProgressBar::new_spinner();
        pb.set_style(
            ProgressStyle::default_spinner()
                .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"])
                .template("{spinner:.cyan} {msg}")
                .unwrap(),
        );
        pb.set_message(message.to_string());
        pb.enable_steady_tick(Duration::from_millis(80));
        pb
    }

    /// Mark task as completed successfully
    pub fn finish_ok(pb: &ProgressBar, message: &str) {
        pb.finish_with_message(format!("[OK] {}", message));
    }

    /// Mark task as failed
    pub fn finish_err(pb: &ProgressBar, message: &str) {
        pb.finish_with_message(format!("[FAIL] {}", message));
    }

    /// Create a progress bar for longer operations
    pub fn create_bar(total: u64, message: &str) -> ProgressBar {
        let pb = ProgressBar::new(total);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.cyan} {msg} [{bar:40.cyan/blue}] {pos}/{len}")
                .unwrap(),
        );
        pb.set_message(message.to_string());
        pb
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_progress_creation() {
        let pb = Progress::create_spinner("Testing...");
        assert!(!pb.is_finished());
        pb.finish_ok("test");
    }
}
