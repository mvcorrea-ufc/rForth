//! Interface traits for breaking circular dependencies
//!
//! This module contains trait definitions that need to be shared between
//! different modules without creating circular imports.

use crate::ForthResult;
use crate::core::{DataStack, ReturnStack};
use crate::core::dictionary::Dictionary;

/// Interface that abstracts minimal VM operations needed by primitive functions
/// 
/// This trait breaks the circular dependency by providing only essential operations
/// that primitives need, without referencing any core module types directly.
pub trait VmInterface {
    /// Push a value onto the data stack
    fn push(&mut self, value: i32) -> ForthResult;
    
    /// Pop a value from the data stack  
    fn pop(&mut self) -> ForthResult<i32>;
    
    /// Peek at the top value of the data stack without removing it
    fn peek(&self) -> ForthResult<i32>;
    
    /// Get the depth of the data stack
    fn stack_depth(&self) -> usize;
    
    /// Clear the data stack
    fn clear_stack(&mut self);
    
    /// Output text to the VM's output buffer
    fn output(&mut self, text: &str);
    
    /// Set the VM's running state
    fn set_running(&mut self, running: bool);
    
    /// Check if the VM is in compilation mode
    fn is_compiling(&self) -> bool;
    
    /// Execute a multi-line Forth program
    fn execute_program(&mut self, program: &str) -> ForthResult;
    
    /// Get mutable access to the data stack
    fn data_stack(&mut self) -> &mut DataStack;
    
    /// Get mutable access to the return stack  
    fn return_stack(&mut self) -> &mut ReturnStack;
    
    /// Get mutable access to the dictionary
    fn dictionary(&mut self) -> &mut Dictionary;
    
    /// Add instruction to current word being compiled
    fn add_to_compilation(&mut self, instruction: crate::core::instruction::Instruction) -> ForthResult;
    
    /// Finish compilation and add word to dictionary
    fn finish_compiling(&mut self) -> ForthResult;
}