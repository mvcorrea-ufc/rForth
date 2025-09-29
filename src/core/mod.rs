//! Core Forth interpreter implementation
//! 
//! This module contains the fundamental components of the Forth interpreter:
//! - Stack data structure and operations
//! - Dictionary for word storage and lookup
//! - Parser for tokenizing and parsing Forth source code
//! - Virtual machine for executing Forth programs
//! - Protection system for production safety

pub mod stack;
pub mod dictionary;
pub mod parser;
pub mod instruction;
pub mod vm;
pub mod primitives;
pub mod protection;

pub use stack::*;
pub use dictionary::*;
pub use parser::*;
pub use instruction::*;
pub use vm::*;
pub use protection::*;
// Primitives module is available, but functions accessed via primitives::init_primitives
// to avoid potential re-export conflicts
