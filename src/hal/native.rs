//! Native (std) implementation of HAL for development and testing

use crate::ForthResult;
use crate::hal::PlatformHAL;
use heapless::String;

/// Native HAL implementation for development
pub struct NativeHAL;

impl NativeHAL {
    /// Create new native HAL
    pub fn new() -> Self {
        Self
    }
}

impl PlatformHAL for NativeHAL {
    fn platform_name(&self) -> &'static str {
        "Native (x86_64)"
    }
    
    fn clock_frequency(&self) -> u32 {
        // Return a reasonable default for desktop systems
        3_000_000_000 // 3 GHz
    }
    
    fn available_memory(&self) -> usize {
        // Return available system memory (simplified)
        1_073_741_824 // 1 GB
    }
    
    fn core_count(&self) -> usize {
        // Use number of logical CPUs
        #[cfg(feature = "std")]
        {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
        }
        #[cfg(not(feature = "std"))]
        {
            1
        }
    }
    
    fn init(&mut self) -> ForthResult {
        // No special initialization needed for native
        Ok(())
    }
    
    fn print(&self, text: &str) {
        #[cfg(feature = "std")]
        {
            print!("{}", text);
        }
        #[cfg(not(feature = "std"))]
        {
            // In no_std, we can't print directly
            // This would need to be handled by the caller
        }
    }
    
    fn read_line(&self) -> Option<String<256>> {
        #[cfg(feature = "std")]
        {
            use std::io::{self, Write};
            
            print!("rForth> ");
            io::stdout().flush().unwrap();
            
            let mut input = std::string::String::new();
            match io::stdin().read_line(&mut input) {
                Ok(_) => {
                    let trimmed = input.trim();
                    String::try_from(trimmed).ok()
                }
                Err(_) => None,
            }
        }
        #[cfg(not(feature = "std"))]
        {
            None
        }
    }
}

impl Default for NativeHAL {
    fn default() -> Self {
        Self::new()
    }
}
