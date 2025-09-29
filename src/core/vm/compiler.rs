//! Compilation engine for Forth control structures
//!
//! This module handles the compilation of Forth control structures into
//! instruction sequences with proper address back-patching.

use crate::{ForthError, ForthResult};
use crate::core::ParsedElement;
use crate::core::dictionary::Dictionary;
use super::{
    instruction::{Instruction as CompileInstruction, InstructionEngine, CompileControlBlock, CompileControlType},
    optimizer::InstructionOptimizer
};
use heapless::{String, Vec};

/// Maximum control stack depth for nested structures
pub const MAX_CONTROL_STACK_DEPTH: usize = 32;

/// Control stack for tracking nested control structures during compilation
pub type CompileControlStack = Vec<CompileControlBlock, MAX_CONTROL_STACK_DEPTH>;

/// Forth compiler for control structures with optimization
pub struct ForthCompiler {
    /// Instruction engine for emitting compiled code
    pub instruction_engine: InstructionEngine,
    /// Control stack for compilation state
    pub compile_control_stack: CompileControlStack,
    /// Instruction sequence optimizer
    pub optimizer: InstructionOptimizer,
}

impl ForthCompiler {
    /// Create a new compiler with optimization enabled
    pub fn new() -> Self {
        Self {
            instruction_engine: InstructionEngine::new(),
            compile_control_stack: Vec::new(),
            optimizer: InstructionOptimizer::new(),
        }
    }

    /// Clear compiler state
    pub fn clear(&mut self) {
        self.instruction_engine.clear();
        self.compile_control_stack.clear();
        self.optimizer = InstructionOptimizer::new();
    }

    /// Enable or disable optimizations
    pub fn set_optimization_enabled(&mut self, enabled: bool) {
        self.optimizer.set_enabled(enabled);
    }

    /// Get optimization statistics
    pub fn get_optimization_stats(&self) -> (u32, &str) {
        self.optimizer.get_stats()
    }

    /// Compile elements into instructions
    pub fn compile_elements(&mut self, elements: &[ParsedElement], dictionary: &Dictionary) -> ForthResult {
        for element in elements {
            self.compile_element(element, dictionary)?;
        }
        Ok(())
    }

    /// Finish compilation with optimization pass
    pub fn finish_compilation(&mut self) -> ForthResult {
        // Apply optimizations to the compiled instruction sequence
        self.optimizer.optimize_sequence(&mut self.instruction_engine.instructions)?;
        Ok(())
    }

    /// Compile a single element into instructions
    pub fn compile_element(&mut self, element: &ParsedElement, dictionary: &Dictionary) -> ForthResult {
        match element {
            ParsedElement::Number(n) => {
                self.instruction_engine.emit(CompileInstruction::Literal(*n))?;
            }
            ParsedElement::Word(word) => {
                // Handle control structure words during compilation
                match word.to_uppercase().as_str() {
                    "IF" => return self.compile_if(),
                    "ELSE" => return self.compile_else(),
                    "THEN" => return self.compile_then(),
                    "DO" => return self.compile_do(),
                    "LOOP" => return self.compile_loop(),
                    "+LOOP" => return self.compile_plus_loop(),
                    "." => {
                        self.instruction_engine.emit(CompileInstruction::Print)?;
                    }
                    "DROP" => {
                        self.instruction_engine.emit(CompileInstruction::Drop)?;
                    }
                    "CR" => {
                        self.instruction_engine.emit(CompileInstruction::PrintNewline)?;
                    }
                    "I" => {
                        self.instruction_engine.emit(CompileInstruction::LoopIndex)?;
                    }
                    "J" => {
                        self.instruction_engine.emit(CompileInstruction::OuterLoopIndex)?;
                    }
                    "K" => {
                        self.instruction_engine.emit(CompileInstruction::ThirdLoopIndex)?;
                    }
                    "L" => {
                        self.instruction_engine.emit(CompileInstruction::FourthLoopIndex)?;
                    }
                    "LEAVE" => {
                        self.instruction_engine.emit(CompileInstruction::Leave)?;
                    }
                    _ => {
                        // Look up word in dictionary and emit Call instruction
                        if let Some((index, _entry)) = dictionary.lookup(word) {
                            self.instruction_engine.emit(CompileInstruction::Call(index))?;
                        } else {
                            // Unknown word - this is an error in compilation mode
                            return Err(ForthError::UnknownWord(
                                String::try_from(word.as_str()).unwrap_or_else(|_| String::new())
                            ));
                        }
                    }
                }
            }
            ParsedElement::String(_) => {
                // TODO: Handle string compilation
            }
            ParsedElement::Comment(_) => {
                // Comments are ignored during compilation
            }
        }
        Ok(())
    }

    /// Compile IF control structure - emits ZBranch with placeholder address
    /// 
    /// # Compilation-Based Control Flow Architecture
    /// 
    /// This method implements the **forward reference compilation** pattern used in
    /// production Forth systems. Key aspects:
    /// 
    /// ## 1. Two-Phase Compilation
    /// - **Phase 1**: Emit ZBranch with placeholder address (0)
    /// - **Phase 2**: Back-patch address when ELSE/THEN is encountered
    /// 
    /// ## 2. Control Stack Management
    /// Uses a compile-time control stack (separate from runtime stack) to track
    /// nested control structures. Each IF pushes a control block containing:
    /// - ZBranch instruction address for back-patching
    /// - Control structure type (IF, ELSE, etc.)
    /// - Nesting state for complex structures
    /// 
    /// ## 3. Architecture Benefits vs Skip-Execution
    /// **Previous approach**: Interpretation-based skip_execution that failed with:
    /// ```forth
    /// 1 IF 0 IF 42 ELSE 99 THEN THEN  ; Stack underflow!
    /// ```
    /// 
    /// **Current approach**: Compiles to proper branch instructions:
    /// ```
    /// Literal(1), ZBranch(end), Literal(0), ZBranch(else), Literal(42), Branch(end2), Literal(99)
    /// ```
    /// 
    /// This matches the compilation strategy of libforth, cforth, and other proven implementations.
    fn compile_if(&mut self) -> ForthResult {
        // Emit ZBranch instruction with placeholder address (0)
        // The address will be back-patched by compile_else() or compile_then()
        let zbranch_addr = self.instruction_engine.emit(CompileInstruction::ZBranch(0))?;
        
        // Push control block onto compilation control stack for tracking
        let control_block = CompileControlBlock::new_if(zbranch_addr);
        self.compile_control_stack.push(control_block).map_err(|_| ForthError::OutOfMemory)?;
        
        Ok(())
    }

    /// Compile ELSE control structure - handles branch patching
    fn compile_else(&mut self) -> ForthResult {
        // Get the IF control block
        if let Some(control_block) = self.compile_control_stack.last_mut() {
            match control_block.kind {
                CompileControlType::If => {
                    // Emit Branch instruction for IF-true case to skip ELSE
                    let branch_addr = self.instruction_engine.emit(CompileInstruction::Branch(0))?;
                    
                    // Patch the ZBranch from IF to point here (ELSE branch)
                    if let Some(if_addr) = control_block.if_addr {
                        self.instruction_engine.patch_instruction(if_addr, 
                            CompileInstruction::ZBranch(self.instruction_engine.here()))?;
                    }
                    
                    // Convert control block to ELSE type
                    control_block.to_else(branch_addr);
                }
                _ => {
                    return Err(ForthError::CompileError(
                        String::try_from("ELSE without matching IF").unwrap_or_else(|_| String::new())
                    ));
                }
            }
        } else {
            return Err(ForthError::CompileError(
                String::try_from("ELSE without IF").unwrap_or_else(|_| String::new())
            ));
        }
        
        Ok(())
    }

    /// Compile THEN control structure - resolves forward references
    fn compile_then(&mut self) -> ForthResult {
        // Get the IF or ELSE control block
        if let Some(control_block) = self.compile_control_stack.pop() {
            let here = self.instruction_engine.here();
            
            match control_block.kind {
                CompileControlType::If => {
                    // Simple IF-THEN: patch the ZBranch to point here
                    if let Some(if_addr) = control_block.if_addr {
                        self.instruction_engine.patch_instruction(if_addr, 
                            CompileInstruction::ZBranch(here))?;
                    }
                }
                CompileControlType::Else => {
                    // IF-ELSE-THEN: patch the ELSE Branch to point here
                    if let Some(else_addr) = control_block.else_addr {
                        self.instruction_engine.patch_instruction(else_addr, 
                            CompileInstruction::Branch(here))?;
                    }
                }
                _ => {
                    return Err(ForthError::CompileError(
                        String::try_from("THEN without matching IF").unwrap_or_else(|_| String::new())
                    ));
                }
            }
        } else {
            return Err(ForthError::CompileError(
                String::try_from("THEN without IF").unwrap_or_else(|_| String::new())
            ));
        }

        Ok(())
    }

    /// Compile DO control structure - emits DoLoop instruction
    fn compile_do(&mut self) -> ForthResult {
        // Emit DoLoop instruction to set up loop context
        self.instruction_engine.emit(CompileInstruction::DoLoop)?;
        
        // Push DO control block for LOOP to reference
        let control_block = CompileControlBlock::new_do(self.instruction_engine.here() - 1);
        self.compile_control_stack.push(control_block).map_err(|_| ForthError::OutOfMemory)?;
        
        Ok(())
    }

    /// Compile LOOP control structure - emits Loop instruction with back-reference
    fn compile_loop(&mut self) -> ForthResult {
        // Get the DO control block
        if let Some(control_block) = self.compile_control_stack.pop() {
            match control_block.kind {
                CompileControlType::Do => {
                    // Emit Loop instruction with address to jump back to (after DO)
                    if let Some(do_addr) = control_block.if_addr {
                        let loop_start = do_addr + 1;
                        self.instruction_engine.emit(CompileInstruction::Loop(loop_start))?;
                    } else {
                        return Err(ForthError::CompileError(
                            String::try_from("Invalid DO control block").unwrap_or_else(|_| String::new())
                        ));
                    }
                }
                _ => {
                    return Err(ForthError::CompileError(
                        String::try_from("LOOP without matching DO").unwrap_or_else(|_| String::new())
                    ));
                }
            }
        } else {
            return Err(ForthError::CompileError(
                String::try_from("LOOP without DO").unwrap_or_else(|_| String::new())
            ));
        }
        
        Ok(())
    }

    /// Compile +LOOP control structure - emits PlusLoop instruction with back-reference
    fn compile_plus_loop(&mut self) -> ForthResult {
        // Get the DO control block
        if let Some(control_block) = self.compile_control_stack.pop() {
            match control_block.kind {
                CompileControlType::Do => {
                    // Emit PlusLoop instruction with address to jump back to (after DO)
                    if let Some(do_addr) = control_block.if_addr {
                        let loop_start = do_addr + 1;
                        self.instruction_engine.emit(CompileInstruction::PlusLoop(loop_start))?;
                    } else {
                        return Err(ForthError::CompileError(
                            String::try_from("Invalid DO control block").unwrap_or_else(|_| String::new())
                        ));
                    }
                }
                _ => {
                    return Err(ForthError::CompileError(
                        String::try_from("+LOOP without matching DO").unwrap_or_else(|_| String::new())
                    ));
                }
            }
        } else {
            return Err(ForthError::CompileError(
                String::try_from("+LOOP without DO").unwrap_or_else(|_| String::new())
            ));
        }
        
        Ok(())
    }
}

impl Default for ForthCompiler {
    fn default() -> Self {
        Self::new()
    }
}
