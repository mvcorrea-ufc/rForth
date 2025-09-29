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

#[cfg(feature = "std")]
use std::fmt;
#[cfg(not(feature = "std"))]
use core::fmt;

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
    /// Execution timeout - instruction count exceeded
    InstructionCountExceeded {
        /// Number of instructions executed
        executed: u64,
        /// Maximum allowed instructions
        limit: u64,
    },
    /// Execution timeout - wall clock time exceeded
    WallClockTimeExceeded {
        /// Elapsed time in milliseconds
        elapsed_ms: u64,
        /// Maximum allowed time in milliseconds
        limit_ms: u64,
    },
    /// Control stack overflow - too many nested structures
    ControlStackOverflow {
        /// Current depth
        depth: usize,
        /// Maximum allowed depth
        limit: usize,
    },
    /// Call stack overflow - too deep recursion
    CallStackOverflow {
        /// Current depth
        depth: usize,
        /// Maximum allowed depth
        limit: usize,
    },
    /// Resource exhaustion - approaching memory limits
    ResourceWarning(heapless::String<64>),
    /// System protection triggered
    ProtectionTriggered(heapless::String<64>),
}

impl fmt::Display for ForthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ForthError::StackUnderflow => write!(f, "Stack underflow - attempted to pop from empty stack"),
            ForthError::StackOverflow => write!(f, "Stack overflow - stack exceeded maximum size"),
            ForthError::DivisionByZero => write!(f, "Division by zero"),
            ForthError::UnknownWord(word) => write!(f, "Unknown word: {}", word.as_str()),
            ForthError::CompileError(msg) => write!(f, "Compilation error: {}", msg.as_str()),
            ForthError::OutOfMemory => write!(f, "Out of memory"),
            ForthError::IoError => write!(f, "I/O error"),
            ForthError::NetworkError => write!(f, "Network error"),
            ForthError::ParseError(msg) => write!(f, "Parse error: {}", msg.as_str()),
            ForthError::LoopContinue => write!(f, "Loop continue signal (internal use)"),
            ForthError::SkipLoop => write!(f, "Skip loop signal"),
            ForthError::InstructionCountExceeded { executed, limit } => {
                write!(f, "Instruction count exceeded: executed {} of {} maximum", executed, limit)
            }
            ForthError::WallClockTimeExceeded { elapsed_ms, limit_ms } => {
                write!(f, "Wall clock time exceeded: {}ms elapsed, {}ms limit", elapsed_ms, limit_ms)
            }
            ForthError::ControlStackOverflow { depth, limit } => {
                write!(f, "Control stack overflow: depth {} exceeds limit {}", depth, limit)
            }
            ForthError::CallStackOverflow { depth, limit } => {
                write!(f, "Call stack overflow: depth {} exceeds limit {}", depth, limit)
            }
            ForthError::ResourceWarning(msg) => write!(f, "Resource warning: {}", msg.as_str()),
            ForthError::ProtectionTriggered(msg) => write!(f, "Protection triggered: {}", msg.as_str()),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ForthError {}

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
