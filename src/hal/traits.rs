//! HAL traits for cross-platform compatibility

use crate::ForthResult;

/// Platform HAL trait for hardware abstraction
pub trait PlatformHAL {
    /// Get platform name
    fn platform_name(&self) -> &'static str;
    
    /// Get clock frequency in Hz
    fn clock_frequency(&self) -> u32;
    
    /// Get available memory in bytes
    fn available_memory(&self) -> usize;
    
    /// Get number of CPU cores
    fn core_count(&self) -> usize;
    
    /// Platform initialization
    fn init(&mut self) -> ForthResult;
    
    /// Print output (for development)
    fn print(&self, text: &str);
    
    /// Read line input (for REPL)
    fn read_line(&self) -> Option<heapless::String<256>>;
}

/// Enhanced REPL HAL trait for interactive features (requires std)
#[cfg(feature = "interactive")]
pub trait InteractiveHAL: PlatformHAL {
    /// Read line with history and completion support
    fn read_line_interactive(&mut self, prompt: &str) -> Result<Option<std::string::String>, Box<dyn std::error::Error>>;
    
    /// Add line to history
    fn add_history(&mut self, line: &str);
    
    /// Load history from file
    fn load_history(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    
    /// Save history to file
    fn save_history(&mut self) -> Result<(), Box<dyn std::error::Error>>;
        
    /// Update completion words (for dictionary updates)
    fn update_completion_words(&mut self, words: Vec<std::string::String>);
}
