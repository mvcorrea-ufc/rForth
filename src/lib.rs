//! # rForth - Rust Forth Implementation for Embedded Systems
//!
//! A modern, embedded-first Forth interpreter written in Rust with support for:
//! - Multi-core ESP32 microcontrollers
//! - Async/await execution model
//! - LLM API integration for AI-driven development
//! - GitHub-based word repository system
//! - Cross-platform architecture support
//!
//! ## Features
//! 
//! - **no_std compatible**: Runs on resource-constrained embedded systems
//! - **Memory safe**: Leverages Rust's ownership system for safety
//! - **Real-time safe**: Deterministic execution with interrupt safety
//! - **Network native**: Built-in WiFi and IoT protocol support
//! - **AI integrated**: Direct LLM API for intelligent code development

#![cfg_attr(not(feature = "std"), no_std)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

pub mod interfaces;
pub mod core;
pub mod hal;

#[cfg(feature = "llm-api")]
pub mod api;

/// Core error types for rForth operations
#[derive(Debug, Clone, PartialEq)]
pub enum ForthError {
    /// Stack underflow - attempted to pop from empty stack
    StackUnderflow,
    /// Stack overflow - stack exceeded maximum size
    StackOverflow,
    /// Division by zero
    DivisionByZero,
    /// Unknown word encountered
    UnknownWord(heapless::String<32>),
    /// Compilation error
    CompileError(heapless::String<64>),
    /// Memory allocation error
    OutOfMemory,
    /// I/O error
    IoError,
    /// Network error
    NetworkError,
    /// Parse error
    ParseError(heapless::String<32>),
    /// Loop continue signal (internal use)
    LoopContinue,
    /// Skip loop signal (for ?DO when limit equals index)
    SkipLoop,
}

/// Result type for Forth operations
pub type ForthResult<T = ()> = Result<T, ForthError>;

/// Version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Build information
pub fn build_info() -> &'static str {
    concat!(
        "rForth v", env!("CARGO_PKG_VERSION"), " ",
        "built with Rust"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }
    
    #[test]
    fn test_build_info() {
        let info = build_info();
        assert!(info.contains("rForth"));
        assert!(info.contains(VERSION));
    }
}
