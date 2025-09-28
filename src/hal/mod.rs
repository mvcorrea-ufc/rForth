//! Hardware Abstraction Layer (HAL) for rForth
//!
//! This module provides hardware abstraction traits and implementations
//! to support multiple target architectures while maintaining a consistent
//! API for the Forth virtual machine.

pub mod traits;
pub mod native;

#[cfg(feature = "esp32-c3")]
pub mod esp32;

pub use traits::*;

/// Initialize the appropriate HAL for the current target
#[cfg(feature = "std")]
pub fn init_hal() -> Box<dyn PlatformHAL> {
    Box::new(native::NativeHAL::new())
}

#[cfg(all(feature = "esp32-c3", not(feature = "std")))]
pub fn init_hal() -> Box<dyn PlatformHAL> {
    Box::new(esp32::ESP32HAL::new())
}

#[cfg(all(not(feature = "std"), not(feature = "esp32-c3")))]
pub fn init_hal() -> Box<dyn PlatformHAL> {
    // Default to a minimal implementation for unknown targets
    Box::new(native::NativeHAL::new())
}
