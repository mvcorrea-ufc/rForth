//! Core Forth interpreter implementation
//! 
//! This module contains the fundamental components of the Forth interpreter:
//! - Stack data structure and operations
//! - Dictionary for word storage and lookup
//! - Parser for tokenizing and parsing Forth source code
//! - Virtual machine for executing Forth programs

pub mod stack;
pub mod dictionary;
pub mod parser;
pub mod instruction;
pub mod vm;
pub mod primitives;

pub use stack::*;
pub use dictionary::*;
pub use parser::*;
pub use instruction::*;
pub use vm::*;
// TEMPORARILY DISABLED - CAUSES CIRCULAR DEPENDENCY
// pub use primitives::*;
