//! VM-specific instruction handling and compilation support
//!
//! This module extends the core instruction system with VM-specific functionality:
//! - Control structure compilation support
//! - Instruction execution engine  
//! - Loop context management
//!
//! The core Instruction enum is defined in core::instruction to avoid circular dependencies.

use crate::{ForthError, ForthResult};
use heapless::{String, Vec};

// Re-export core instruction types
pub use crate::core::instruction::{Instruction, MAX_INSTRUCTIONS};

/// Instruction memory for compiled Forth code
pub type InstructionMemory = Vec<Instruction, MAX_INSTRUCTIONS>;

/// Control structure information for compilation
#[derive(Debug, Clone)]
pub struct CompileControlBlock {
    /// Type of control structure
    pub kind: CompileControlType,
    /// Address of IF instruction (ZBranch)
    pub if_addr: Option<usize>,
    /// Address of ELSE branch instruction (Branch)
    pub else_addr: Option<usize>,
    /// Address where THEN should patch to
    pub then_addr: Option<usize>,
    /// Whether this is in ELSE branch
    pub in_else_branch: bool,
}

/// Types of control structures during compilation
#[derive(Debug, Clone, PartialEq)]
pub enum CompileControlType {
    /// IF control structure
    If,
    /// ELSE control structure (IF that has seen ELSE)
    Else,
    /// DO loop control structure
    Do,
    /// BEGIN control structure
    Begin,
}

impl CompileControlBlock {
    /// Create a new IF control block
    pub fn new_if(if_addr: usize) -> Self {
        Self {
            kind: CompileControlType::If,
            if_addr: Some(if_addr),
            else_addr: None,
            then_addr: None,
            in_else_branch: false,
        }
    }

    /// Convert to ELSE control block
    pub fn to_else(&mut self, else_addr: usize) {
        self.kind = CompileControlType::Else;
        self.else_addr = Some(else_addr);
        self.in_else_branch = true;
    }

    /// Create a new DO control block
    pub fn new_do(do_addr: usize) -> Self {
        Self {
            kind: CompileControlType::Do,
            if_addr: Some(do_addr),  // Reuse if_addr for DO address
            else_addr: None,
            then_addr: None,
            in_else_branch: false,
        }
    }
}

/// Loop context for DO/LOOP execution
#[derive(Debug, Clone)]
pub struct LoopContext {
    /// Current loop index
    pub index: i32,
    /// Loop limit
    pub limit: i32,
    /// Address to branch back to (DO instruction + 1)
    pub loop_start: usize,
}

/// Maximum nested loops
pub const MAX_LOOP_DEPTH: usize = 16;

/// Loop stack for nested DO/LOOP execution
pub type LoopStack = Vec<LoopContext, MAX_LOOP_DEPTH>;

/// Instruction execution engine
#[derive(Debug)]
pub struct InstructionEngine {
    /// Compiled instruction memory
    pub instructions: InstructionMemory,
    /// Current instruction pointer
    pub ip: usize,
    /// Loop context stack for nested DO/LOOP
    pub loop_stack: LoopStack,
}

impl InstructionEngine {
    /// Create a new instruction engine
    pub fn new() -> Self {
        Self {
            instructions: Vec::new(),
            ip: 0,
            loop_stack: Vec::new(),
        }
    }

    /// Add an instruction to the compiled code
    pub fn emit(&mut self, instruction: Instruction) -> ForthResult<usize> {
        let addr = self.instructions.len();
        self.instructions.push(instruction).map_err(|_| ForthError::OutOfMemory)?;
        Ok(addr)
    }

    /// Patch a branch instruction at the given address
    pub fn patch_branch(&mut self, addr: usize, target: usize) -> ForthResult {
        if addr >= self.instructions.len() {
            return Err(ForthError::CompileError(
                String::try_from("Invalid branch address").unwrap_or_default()
            ));
        }

        match &mut self.instructions[addr] {
            Instruction::Branch(_) => {
                self.instructions[addr] = Instruction::Branch(target);
            }
            Instruction::ZBranch(_) => {
                self.instructions[addr] = Instruction::ZBranch(target);
            }
            _ => {
                return Err(ForthError::CompileError(
                    String::try_from("Cannot patch non-branch instruction").unwrap_or_default()
                ));
            }
        }
        Ok(())
    }

    /// Get current instruction address (for forward references)
    pub fn here(&self) -> usize {
        self.instructions.len()
    }

    /// Reset instruction pointer to beginning
    pub fn reset_ip(&mut self) {
        self.ip = 0;
    }

    /// Clear all instructions
    pub fn clear(&mut self) {
        self.instructions.clear();
        self.ip = 0;
        self.loop_stack.clear();
    }

    /// Patch an instruction at a specific address (for forward reference resolution)
    pub fn patch_instruction(&mut self, addr: usize, instruction: Instruction) -> ForthResult<()> {
        if addr < self.instructions.len() {
            self.instructions[addr] = instruction;
            Ok(())
        } else {
            Err(ForthError::CompileError(
                String::try_from("Invalid patch address").unwrap_or_else(|_| String::new())
            ))
        }
    }
}
