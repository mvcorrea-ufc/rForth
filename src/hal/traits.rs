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
