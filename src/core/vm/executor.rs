//! Instruction execution engine for compiled Forth code
//!
//! This module handles the execution of compiled instruction sequences with
//! proper instruction pointer management and loop context tracking.
//!
//! # Stack Overflow Prevention
//! 
//! This module implements an iterative execution model to prevent stack overflow
//! that was previously caused by recursive function calls in word execution.

use crate::{ForthError, ForthResult};
use crate::core::stack::DataStack;
use crate::core::protection::{ProtectionState, StackType};
use super::instruction::{Instruction as CompileInstruction, InstructionEngine};
use heapless::{String, Vec};

/// Maximum call depth to prevent infinite recursion
const MAX_CALL_DEPTH: usize = 16;

/// Execution frame for a single word or instruction sequence
#[derive(Debug, Clone)]
pub struct ExecutionFrame {
    /// Instructions being executed in this frame
    pub instructions: Vec<CompileInstruction, 128>,
    /// Current instruction pointer within this frame
    pub ip: usize,
    /// Name of the word being executed (for debugging)
    pub word_name: Option<String<32>>,
}

impl ExecutionFrame {
    /// Create a new execution frame
    pub fn new(instructions: Vec<CompileInstruction, 128>, word_name: Option<String<32>>) -> Self {
        Self {
            instructions,
            ip: 0,
            word_name,
        }
    }
    
    /// Get the current instruction, if any
    pub fn current_instruction(&self) -> Option<&CompileInstruction> {
        self.instructions.get(self.ip)
    }
    
    /// Advance to the next instruction
    pub fn advance(&mut self) {
        self.ip += 1;
    }
    
    /// Jump to a specific instruction address
    pub fn jump_to(&mut self, addr: usize) {
        self.ip = addr;
    }
    
    /// Check if this frame has completed execution
    pub fn is_complete(&self) -> bool {
        self.ip >= self.instructions.len()
    }
    
    /// Get remaining instruction count
    pub fn remaining_instructions(&self) -> usize {
        if self.ip < self.instructions.len() {
            self.instructions.len() - self.ip
        } else {
            0
        }
    }
}

/// Execution context managing the call stack for iterative execution
#[derive(Debug)]
pub struct ExecutionContext {
    /// Call stack of execution frames
    call_stack: Vec<ExecutionFrame, MAX_CALL_DEPTH>,
    /// Current frame being executed
    current_frame: Option<ExecutionFrame>,
    /// Current call depth for monitoring
    call_depth: usize,
    /// Maximum call depth reached
    max_call_depth_reached: usize,
}

impl ExecutionContext {
    /// Create a new execution context
    pub fn new() -> Self {
        Self {
            call_stack: Vec::new(),
            current_frame: None,
            call_depth: 0,
            max_call_depth_reached: 0,
        }
    }
    
    /// Push a new execution frame (like a function call)
    pub fn push_frame(&mut self, frame: ExecutionFrame) -> ForthResult {
        // Check call depth limit
        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(ForthError::StackOverflow);
        }
        
        // If there's a current frame, save it to the call stack
        if let Some(current) = self.current_frame.take() {
            self.call_stack.push(current).map_err(|_| ForthError::StackOverflow)?;
        }
        
        // Set new current frame
        self.current_frame = Some(frame);
        self.call_depth += 1;
        self.max_call_depth_reached = self.max_call_depth_reached.max(self.call_depth);
        
        Ok(())
    }
    
    /// Pop the current execution frame (like a function return)
    pub fn pop_frame(&mut self) -> Option<ExecutionFrame> {
        let completed_frame = self.current_frame.take();
        
        // Restore previous frame from call stack
        if let Some(previous_frame) = self.call_stack.pop() {
            self.current_frame = Some(previous_frame);
        }
        
        if self.call_depth > 0 {
            self.call_depth -= 1;
        }
        
        completed_frame
    }
    
    /// Get mutable reference to current frame
    pub fn current_frame_mut(&mut self) -> Option<&mut ExecutionFrame> {
        self.current_frame.as_mut()
    }
    
    /// Get reference to current frame
    pub fn current_frame(&self) -> Option<&ExecutionFrame> {
        self.current_frame.as_ref()
    }
    
    /// Check if execution context is empty (no more frames to execute)
    pub fn is_empty(&self) -> bool {
        self.current_frame.is_none() && self.call_stack.is_empty()
    }
    
    /// Get current call depth
    pub fn call_depth(&self) -> usize {
        self.call_depth
    }
    
    /// Get maximum call depth reached during execution
    pub fn max_call_depth_reached(&self) -> usize {
        self.max_call_depth_reached
    }
    
    /// Reset the execution context
    pub fn clear(&mut self) {
        self.call_stack.clear();
        self.current_frame = None;
        self.call_depth = 0;
        self.max_call_depth_reached = 0;
    }
}

/// Forth instruction executor with protection monitoring
pub struct ForthExecutor<'a> {
    /// Reference to data stack for stack operations
    pub data_stack: &'a mut DataStack,
    /// Reference to instruction engine
    pub instruction_engine: &'a mut InstructionEngine,
    /// Protection state for monitoring resource usage
    pub protection: &'a mut ProtectionState,
}

impl<'a> ForthExecutor<'a> {
    /// Create a new executor with protection monitoring
    pub fn new(data_stack: &'a mut DataStack, instruction_engine: &'a mut InstructionEngine, protection: &'a mut ProtectionState) -> Self {
        Self {
            data_stack,
            instruction_engine,
            protection,
        }
    }
    
    /// Create a new executor without protection (for backwards compatibility)
    /// 
    /// Note: This method is deprecated and should not be used in production.
    /// It uses a disabled protection state to maintain API compatibility.
    pub fn new_unprotected(data_stack: &'a mut DataStack, instruction_engine: &'a mut InstructionEngine, fallback_protection: &'a mut ProtectionState) -> Self {
        // Caller must provide a fallback protection state
        // Set it to disabled mode for backwards compatibility
        fallback_protection.config.enabled = false;
        Self {
            data_stack,
            instruction_engine,
            protection: fallback_protection,
        }
    }
    
    /// Execute instructions iteratively without recursion to prevent stack overflow
    /// 
    /// This replaces the previous recursive execution model that caused stack overflow.
    /// Uses an explicit call stack (ExecutionContext) to manage word calls iteratively.
    pub fn execute_instructions_iteratively(&mut self, 
                                           initial_instructions: Vec<CompileInstruction, 128>,
                                           word_name: Option<String<32>>) -> ForthResult {
        let mut execution_context = ExecutionContext::new();
        
        // Start with initial frame
        let initial_frame = ExecutionFrame::new(initial_instructions, word_name);
        execution_context.push_frame(initial_frame)?;
        
        // Main execution loop - NO RECURSION
        while !execution_context.is_empty() {
            // Get current instruction info before borrowing execution_context mutably
            let (instruction_option, should_pop_frame) = {
                if let Some(current_frame) = execution_context.current_frame() {
                    (current_frame.current_instruction().cloned(), current_frame.is_complete())
                } else {
                    (None, true)
                }
            };
            
            if should_pop_frame || instruction_option.is_none() {
                execution_context.pop_frame();
                continue;
            }
            
            if let Some(instruction) = instruction_option {
                match instruction {
                    CompileInstruction::Literal(value) => {
                        self.data_stack.push(value)?;
                        if let Some(current_frame) = execution_context.current_frame_mut() {
                            current_frame.advance();
                        }
                    }
                    CompileInstruction::Call(_call_index) => {
                        // Call handling requires dictionary access, which is only available at VM level
                        // This should be handled by the VM before reaching the executor
                        return Err(ForthError::CompileError(
                            String::try_from("Call instruction requires VM-level handling").unwrap_or_default()
                        ));
                    }
                    CompileInstruction::DeferredCall(_word_name) => {
                        // DeferredCall handling requires dictionary access, which is only available at VM level
                        // This should be handled by the VM before reaching the executor
                        return Err(ForthError::CompileError(
                            String::try_from("DeferredCall instruction requires VM-level handling").unwrap_or_default()
                        ));
                    }
                    CompileInstruction::Branch(addr) => {
                        if let Some(current_frame) = execution_context.current_frame_mut() {
                            current_frame.jump_to(addr);
                        }
                    }
                    CompileInstruction::ZBranch(addr) => {
                        let condition = self.data_stack.pop()?;
                        if let Some(current_frame) = execution_context.current_frame_mut() {
                            if condition == 0 {
                                current_frame.jump_to(addr);
                            } else {
                                current_frame.advance();
                            }
                        }
                    }
                    CompileInstruction::Return => {
                        // Pop current frame (like function return)
                        execution_context.pop_frame();
                    }
                    CompileInstruction::Drop => {
                        self.data_stack.drop()?;
                        if let Some(current_frame) = execution_context.current_frame_mut() {
                            current_frame.advance();
                        }
                    }
                    CompileInstruction::Print => {
                        // TODO: Implement print functionality 
                        if let Some(current_frame) = execution_context.current_frame_mut() {
                            current_frame.advance();
                        }
                    }
                    CompileInstruction::PrintNewline => {
                        // TODO: Implement newline functionality
                        if let Some(current_frame) = execution_context.current_frame_mut() {
                            current_frame.advance();
                        }
                    }
                    _ => {
                        // Handle other instructions using existing execute_instruction
                        self.execute_instruction(&instruction)?;
                        // Don't advance IP here as execute_instruction handles it
                    }
                }
            }
        }
        
        Ok(())
    }
    
    // Note: handle_call_iteratively and handle_deferred_call_iteratively methods
    // are implemented at the VM level in machine.rs where dictionary access is available

    /// Execute compiled instructions starting from current IP
    pub fn execute_compiled(&mut self) -> ForthResult {
        while self.instruction_engine.ip < self.instruction_engine.instructions.len() {
            // Check instruction count and periodic monitoring
            self.protection.check_instruction_limit()?;
            if self.protection.instruction_count % self.protection.config.resource_monitoring.check_interval == 0 {
                self.protection.periodic_check()?;
            }
            
            let instruction = self.instruction_engine.instructions[self.instruction_engine.ip].clone();
            self.execute_instruction(&instruction)?;
            
            // Only advance IP if instruction didn't set it 
            // Branch, ZBranch, and loop instructions handle IP themselves
            match instruction {
                CompileInstruction::Branch(_) | 
                CompileInstruction::ZBranch(_) |
                CompileInstruction::DoLoop |
                CompileInstruction::Loop(_) |
                CompileInstruction::PlusLoop(_) |
                CompileInstruction::LoopIndex |
                CompileInstruction::OuterLoopIndex |
                CompileInstruction::ThirdLoopIndex |
                CompileInstruction::FourthLoopIndex |
                CompileInstruction::Leave |
                CompileInstruction::StringLiteral(_) |
                CompileInstruction::PrintString |
                CompileInstruction::Return => {
                    // These instructions handle IP themselves
                }
                _ => {
                    self.instruction_engine.ip += 1;
                }
            }
        }
        Ok(())
    }

    /// Execute a single compiled instruction
    /// 
    /// # Critical Bug Fixes Documented
    /// 
    /// ## ZBranch Instruction Pointer Management
    /// **Previous Bug**: ZBranch only set IP when condition was zero (branch taken),
    /// but didn't advance IP when condition was non-zero, causing the main execution
    /// loop to advance IP, leading to incorrect execution flow.
    /// 
    /// **Root Cause**: In execute_compiled(), IP advancement logic assumed branch
    /// instructions would handle their own IP, but ZBranch wasn't handling the
    /// non-branching case.
    /// 
    /// **Solution**: ZBranch now explicitly manages IP in both cases:
    /// - condition == 0: Jump to target address
    /// - condition != 0: Advance to next instruction
    /// 
    /// This follows the pattern used in cforth and other proven implementations.
    pub fn execute_instruction(&mut self, instruction: &CompileInstruction) -> ForthResult {
        match instruction {
            CompileInstruction::Literal(value) => {
                self.data_stack.push_protected(*value, self.protection)?;
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::Branch(addr) => {
                // Unconditional jump - always sets IP
                self.instruction_engine.ip = *addr;
                Ok(())
            }
            CompileInstruction::ZBranch(addr) => {
                // Conditional branch - branch if zero (false in Forth)
                let condition = self.data_stack.pop()?;
                if condition == 0 {
                    // Condition is false (zero) - take the branch
                    self.instruction_engine.ip = *addr;
                } else {
                    // Condition is true (non-zero) - continue to next instruction
                    // This explicit IP advancement was the critical fix for stack underflow
                    self.instruction_engine.ip += 1;
                }
                Ok(())
            }
            CompileInstruction::DeferredCall(_) => {
                // DeferredCall should be handled at VM level, not executor level
                // This is a programming error - DeferredCall should be resolved before reaching executor
                Err(ForthError::CompileError(
                    String::try_from("DeferredCall reached executor - should be resolved at VM level").unwrap_or_default()
                ))
            }
            CompileInstruction::Drop => {
                self.data_stack.drop()?;
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::Print => {
                let n = self.data_stack.pop()?;
                // TODO: Proper output handling - for now just format to string
                print!("{} ", n);
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::PrintNewline => {
                println!();
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::Call(_index) => {
                // For now, simplified - just execute primitive by index
                // TODO: Implement proper word calling mechanism
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::Return => {
                // End of instruction sequence
                self.instruction_engine.ip = self.instruction_engine.instructions.len();
                Ok(())
            }
            CompileInstruction::DoLoop => {
                // Pop limit and start from data stack, push loop context
                let start = self.data_stack.pop()?;
                let limit = self.data_stack.pop()?;
                
                // Check control stack protection before pushing loop context
                self.protection.check_stack_depth(StackType::Control, self.instruction_engine.loop_stack.len() + 1)?;
                
                let loop_ctx = super::instruction::LoopContext {
                    index: start,
                    limit,
                    loop_start: self.instruction_engine.ip + 1,
                };
                
                self.instruction_engine.loop_stack.push(loop_ctx)
                    .map_err(|_| ForthError::StackOverflow)?;
                
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::Loop(loop_addr) => {
                // Increment index, check if done
                if let Some(mut ctx) = self.instruction_engine.loop_stack.pop() {
                    ctx.index += 1;
                    if ctx.index < ctx.limit {
                        // Continue loop
                        self.instruction_engine.loop_stack.push(ctx)
                            .map_err(|_| ForthError::StackOverflow)?;
                        self.instruction_engine.ip = *loop_addr;
                    } else {
                        // Exit loop - continue to next instruction
                        self.instruction_engine.ip += 1;
                    }
                } else {
                    return Err(ForthError::CompileError(
                        String::try_from("LOOP without DO").unwrap_or_else(|_| String::new())
                    ));
                }
                Ok(())
            }
            CompileInstruction::PlusLoop(loop_addr) => {
                // Pop increment, add to index, check if done
                let increment = self.data_stack.pop()?;
                if let Some(mut ctx) = self.instruction_engine.loop_stack.pop() {
                    ctx.index += increment;
                    if (increment > 0 && ctx.index < ctx.limit) || 
                       (increment < 0 && ctx.index >= ctx.limit) {
                        // Continue loop
                        self.instruction_engine.loop_stack.push(ctx)
                            .map_err(|_| ForthError::StackOverflow)?;
                        self.instruction_engine.ip = *loop_addr;
                    } else {
                        // Exit loop - continue to next instruction
                        self.instruction_engine.ip += 1;
                    }
                } else {
                    return Err(ForthError::CompileError(
                        String::try_from("+LOOP without DO").unwrap_or_else(|_| String::new())
                    ));
                }
                Ok(())
            }
            CompileInstruction::LoopIndex => {
                // Push current loop index (I)
                if let Some(ctx) = self.instruction_engine.loop_stack.last() {
                    self.data_stack.push_protected(ctx.index, self.protection)?;
                } else {
                    return Err(ForthError::CompileError(
                        String::try_from("I outside of loop").unwrap_or_else(|_| String::new())
                    ));
                }
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::OuterLoopIndex => {
                // Push outer loop index (J)
                if self.instruction_engine.loop_stack.len() >= 2 {
                    let outer_ctx = &self.instruction_engine.loop_stack[self.instruction_engine.loop_stack.len() - 2];
                    self.data_stack.push_protected(outer_ctx.index, self.protection)?;
                } else {
                    return Err(ForthError::CompileError(
                        String::try_from("J outside of nested loop").unwrap_or_else(|_| String::new())
                    ));
                }
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::ThirdLoopIndex => {
                // Push third-level loop index (K)
                if self.instruction_engine.loop_stack.len() >= 3 {
                    let third_ctx = &self.instruction_engine.loop_stack[self.instruction_engine.loop_stack.len() - 3];
                    self.data_stack.push_protected(third_ctx.index, self.protection)?;
                } else {
                    return Err(ForthError::CompileError(
                        String::try_from("K outside of triple-nested loop").unwrap_or_else(|_| String::new())
                    ));
                }
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::FourthLoopIndex => {
                // Push fourth-level loop index (L)
                if self.instruction_engine.loop_stack.len() >= 4 {
                    let fourth_ctx = &self.instruction_engine.loop_stack[self.instruction_engine.loop_stack.len() - 4];
                    self.data_stack.push_protected(fourth_ctx.index, self.protection)?;
                } else {
                    return Err(ForthError::CompileError(
                        String::try_from("L outside of quadruple-nested loop").unwrap_or_else(|_| String::new())
                    ));
                }
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::Leave => {
                // Exit current loop
                if self.instruction_engine.loop_stack.pop().is_some() {
                    // Jump to end of loop - this would need proper address calculation
                    // For now, just continue
                    self.instruction_engine.ip += 1;
                } else {
                    return Err(ForthError::CompileError(
                        String::try_from("LEAVE outside of loop").unwrap_or_else(|_| String::new())
                    ));
                }
                Ok(())
            }
            CompileInstruction::StringLiteral(s) => {
                // Push string address and count on stack for S" word
                // For now, we'll use a simple approach: push length and a dummy address
                // In a real implementation, we'd need proper string memory management
                let len = s.len() as i32;
                self.data_stack.push_protected(0, self.protection)?; // dummy address - TODO: implement proper string memory
                self.data_stack.push_protected(len, self.protection)?;
                self.instruction_engine.ip += 1;
                Ok(())
            }
            CompileInstruction::PrintString => {
                // TYPE word implementation: ( addr u -- )
                let count = self.data_stack.pop()?;
                let _addr = self.data_stack.pop()?; // For now, ignore address
                // TODO: Implement proper string printing from memory address
                // For now, just print placeholder
                print!("(string of {} chars)", count);
                self.instruction_engine.ip += 1;
                Ok(())
            }
        }
    }
}
