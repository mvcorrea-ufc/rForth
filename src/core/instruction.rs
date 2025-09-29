//! Core instruction definitions shared between dictionary and VM
//!
//! This module contains instruction types that need to be shared between
//! the dictionary (for compiled words) and the VM (for execution).
//! By placing it in the core module, we avoid circular dependencies.

use heapless::String;

/// Maximum number of instructions in compiled code
/// Optimized for complex control structures
pub const MAX_INSTRUCTIONS: usize = 256;

/// Instruction types for the Forth virtual machine
#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    /// Push a literal value onto the data stack
    Literal(i32),
    /// Call a primitive or compiled word by index
    Call(usize),
    /// Deferred call - resolve word name at execution time (for recursion)
    DeferredCall(String<32>),
    /// Pop and print top of stack
    Print,
    /// Print newline
    PrintNewline, 
    /// Drop top stack item
    Drop,
    /// Unconditional branch to address
    Branch(usize),
    /// Branch if top of stack is zero (false)
    ZBranch(usize),
    /// Return from current word
    Return,
    /// Initialize DO loop (pop limit and index)
    DoLoop,
    /// Loop increment and check - branch if not done
    Loop(usize),
    /// Plus loop - add increment and check - branch if not done  
    PlusLoop(usize),
    /// Push current loop index
    LoopIndex,
    /// Push outer loop index (J)
    OuterLoopIndex,
    /// Push third loop index (K)
    ThirdLoopIndex,
    /// Push fourth loop index (L)
    FourthLoopIndex,
    /// Exit current loop early
    Leave,
    /// Push string literal onto stack as address and count
    StringLiteral(String<64>),
    /// Print string from address and count on stack (TYPE)
    PrintString,
}