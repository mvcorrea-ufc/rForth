//! Refactored virtual machine implementation for Forth
//!
//! This module provides the main ForthVM that orchestrates all components:
//! - Data and return stacks
//! - Dictionary for word storage  
//! - Parser for input processing
//! - Compiler for control structure compilation
//! - Executor for running compiled instructions

use crate::{ForthError, ForthResult};
use crate::core::{
    DataStack, ReturnStack, Parser, ParsedElement,
    primitives::init_primitives,
    parser::Token,
    protection::{ProtectionConfig, ProtectionState}
};
use crate::interfaces::VmInterface;
use crate::core::dictionary::Dictionary;
use super::{ForthCompiler, ForthExecutor, ExecutionContext, ExecutionFrame};
use heapless::{String, Vec};

/// Output buffer size for I/O operations - reduced to minimize stack usage
const OUTPUT_BUFFER_SIZE: usize = 128;

/// System information structure
#[derive(Debug)]
pub struct SystemInfo {
    /// Number of items on data stack
    pub stack_depth: usize,
    /// Number of items on return stack
    pub return_stack_depth: usize,
    /// Number of words in dictionary
    pub dictionary_size: usize,
    /// Current compilation state
    pub compilation_state: CompilationState,
    /// Whether VM is running
    pub running: bool,
}

/// Compilation state enumeration
#[derive(Debug, Clone, Copy)]
pub enum CompilationState {
    /// Interpreting mode - executing words immediately
    Interpreting,
    /// Compiling mode - adding words to current definition
    Compiling,
}

/// Main Forth Virtual Machine with comprehensive protection
/// 
/// # Architecture Overview
/// 
/// The ForthVM is now organized into specialized modules:
/// - **ForthCompiler**: Handles compilation of control structures to instructions
/// - **ForthExecutor**: Executes compiled instruction sequences  
/// - **Parser**: Tokenizes input into ParsedElements
/// - **Dictionary**: Manages word definitions and primitives
/// - **Stacks**: Data and return stack management
/// - **Protection**: Comprehensive safety mechanisms for production use
/// 
/// # Critical Architecture Decision
/// 
/// This refactored design separates concerns and makes the codebase more maintainable:
/// - vm.rs: High-level orchestration and public API
/// - compiler.rs: All compilation logic and control structure handling
/// - executor.rs: Instruction execution with proper IP management
/// - instruction.rs: Instruction definitions and engine
/// - protection.rs: Safety and resource monitoring
/// 
/// This addresses the previous issue where vm.rs was becoming unwieldy at 1200+ lines.
pub struct ForthVM {
    /// Data stack for operand values
    data_stack: DataStack,
    /// Return stack for control flow
    return_stack: ReturnStack,
    /// Dictionary for word storage
    dictionary: Dictionary,
    /// Parser for input processing
    parser: Parser,
    /// Compiler for control structures
    compiler: ForthCompiler,
    /// Protection system for resource monitoring and limits
    protection: ProtectionState,
    /// Output buffer for display operations
    output_buffer: String<OUTPUT_BUFFER_SIZE>,
    /// Current word being executed (for error reporting)
    current_word: Option<String<32>>,
    /// VM running state
    running: bool,
    /// Compilation state
    compilation_state: CompilationState,
    /// Instructions for word being compiled - optimized for complex nested structures
    compiling_word: Option<(String<32>, Vec<super::instruction::Instruction, 256>)>,
    /// Control stack for word compilation (separate from main control stack)
    word_compile_control_stack: Vec<super::instruction::CompileControlBlock, 32>,
}

impl ForthVM {
    /// Create a new Forth virtual machine with development protection settings
    pub fn new() -> Self {
        Self::new_with_protection(ProtectionConfig::development())
    }
    
    /// Create a new Forth virtual machine with custom protection configuration
    pub fn new_with_protection(protection_config: ProtectionConfig) -> Self {
        let mut vm = Self {
            data_stack: DataStack::new(),
            return_stack: ReturnStack::new(),
            dictionary: Dictionary::new(),
            parser: Parser::new(),
            compiler: ForthCompiler::new(),
            protection: ProtectionState::new(protection_config),
            output_buffer: String::new(),
            current_word: None,
            running: true,
            compilation_state: CompilationState::Interpreting,
            compiling_word: None,
            word_compile_control_stack: Vec::new(),
        };

        // Initialize with primitive words
        if let Err(e) = init_primitives(&mut vm) {
            // In a real implementation, you might want to handle this differently
            panic!("Failed to initialize primitives: {:?}", e);
        }

        vm
    }
    
    /// Create a new Forth virtual machine without primitive initialization
    /// 
    /// # Purpose
    /// 
    /// This method creates a minimal ForthVM instance without loading the standard
    /// primitive word set. It's useful for:
    /// 
    /// - **Custom primitive sets**: When you want to load only specific primitives
    /// - **Testing environments**: When you need a clean VM for unit tests
    /// - **Embedded systems**: When memory usage must be precisely controlled
    /// - **Debugging**: When isolating specific functionality without full system
    /// 
    /// # Usage
    /// 
    /// ```rust
    /// // Create minimal VM
    /// let mut vm = ForthVM::new_minimal();
    /// 
    /// // Manually add only needed primitives
    /// vm.dictionary().add_primitive("+", |vm| {
    ///     let b = vm.data_stack().pop()?;
    ///     let a = vm.data_stack().pop()?;
    ///     vm.data_stack().push(a + b)
    /// })?;
    /// 
    /// // VM is ready for use with custom primitive set
    /// vm.execute_line("2 3 + .")?;
    /// ```
    /// 
    /// # Memory Characteristics
    /// 
    /// - **Data Stack**: 32 elements (128 bytes)
    /// - **Return Stack**: 16 elements (64 bytes) 
    /// - **Dictionary**: Empty, grows as primitives added
    /// - **Compiler**: Ready for word definitions
    /// - **Total**: <1KB initial memory usage
    /// 
    /// # Safety Notes
    /// 
    /// Unlike `new()`, this method will never cause stack overflow during initialization
    /// since it doesn't attempt to load any primitives. The VM is guaranteed to be
    /// in a valid, operational state after creation.
    pub fn new_minimal() -> Self {
        Self::new_minimal_with_protection(ProtectionConfig::development())
    }
    
    /// Create a minimal VM with custom protection configuration
    pub fn new_minimal_with_protection(protection_config: ProtectionConfig) -> Self {
        Self {
            data_stack: DataStack::new(),
            return_stack: ReturnStack::new(),
            dictionary: Dictionary::new(),
            parser: Parser::new(),
            compiler: ForthCompiler::new(),
            protection: ProtectionState::new(protection_config),
            output_buffer: String::new(),
            current_word: None,
            running: true,
            compilation_state: CompilationState::Interpreting,
            compiling_word: None,
            word_compile_control_stack: Vec::new(),
        }
    }
    
    /// Create production-ready VM with strict protection limits
    pub fn new_production() -> Self {
        Self::new_with_protection(ProtectionConfig::production())
    }
    
    /// Create embedded-optimized VM with minimal resource usage
    pub fn new_embedded() -> Self {
        Self::new_with_protection(ProtectionConfig::embedded())
    }
    
    /// Create VM with protection disabled (for trusted code only)
    pub fn new_unprotected() -> Self {
        Self::new_with_protection(ProtectionConfig::disabled())
    }

    /// Get protection configuration (immutable access)
    pub fn protection_config(&self) -> &ProtectionConfig {
        &self.protection.config
    }
    
    /// Get protection execution statistics
    pub fn protection_stats(&self) -> crate::core::protection::ExecutionStats {
        self.protection.get_stats()
    }
    
    /// Update protection configuration
    pub fn set_protection_config(&mut self, config: ProtectionConfig) {
        self.protection.config = config;
    }
    
    /// Enable or disable protection
    pub fn set_protection_enabled(&mut self, enabled: bool) {
        self.protection.config.enabled = enabled;
    }
    
    /// Reset protection state and start monitoring a new execution
    pub fn start_protected_execution(&mut self) {
        self.protection.start_execution();
    }

    /// Execute a line of Forth code with compilation-based control flow and protection
    /// 
    /// # Implementation Notes
    /// 
    /// This method compiles and executes each line independently. For multi-line
    /// control structures (IF...THEN spanning multiple lines), use execute_program()
    /// instead which compiles the entire program before execution.
    /// 
    /// # Protection Features
    /// 
    /// - **Instruction count monitoring**: Tracks and limits total instructions executed
    /// - **Wall clock timeout**: Prevents infinite loops from consuming unlimited time
    /// - **Stack overflow protection**: Monitors all stack depths during execution
    /// - **Resource monitoring**: Periodic checks for memory and performance issues
    /// 
    /// # Previous Issues Fixed
    /// 
    /// - **Stack underflow in control structures**: Previously used interpretation-based
    ///   skip_execution approach that failed with nested structures. Now uses proper
    ///   compilation to branch instructions.
    /// - **Parser line length limits**: Fixed 64-character buffer limit that prevented
    ///   parsing comprehensive test files.
    pub fn execute_line(&mut self, input: &str) -> ForthResult {
        // Start protection monitoring for this execution
        self.protection.start_execution();
        let elements = self.parser.parse_line(input)?;
        
        // Special handling for word definitions starting with ":"
        if !elements.is_empty() {
            if let ParsedElement::Word(word) = &elements[0] {
                if word.as_str() == ":" && elements.len() >= 2 {
                    // Handle word definition: : WORDNAME ...
                    if let ParsedElement::Word(word_name) = &elements[1] {
                        return self.handle_word_definition(word_name.clone(), &elements[2..]);
                    }
                }
            }
        }
        
        // Handle compilation mode - if we're compiling, add to current word
        if self.is_compiling() {
            return self.handle_compilation_mode(&elements);
        }
        
        // Normal interpretation mode
        // Clear previous compilation
        let start_addr = self.compiler.instruction_engine.here();
        
        // Compile phase - convert elements to instructions
        self.compiler.compile_elements(&elements, &self.dictionary)?;
        
        // Execute phase - run compiled instructions
        if self.compiler.instruction_engine.here() > start_addr {
            self.compiler.instruction_engine.ip = start_addr;
            self.execute_compiled_instructions()?;
        }
        
        Ok(())
    }

    /// Execute multiple lines of Forth code
    /// 
    /// # Implementation Strategy
    /// 
    /// This method implements a **compile-then-execute** approach that is essential
    /// for proper control flow handling. It differs from execute_line() by compiling
    /// the entire program before execution, enabling multi-line control structures.
    /// 
    /// # Critical Issues Solved
    /// 
    /// ## 1. Multi-line Control Structures
    /// Previous line-by-line execution failed with structures like:
    /// ```forth
    /// 1 IF 
    ///   42 .
    /// THEN
    /// ```
    /// **Root Cause**: Each line was compiled/executed independently, causing
    /// incomplete control blocks and infinite loops when ZBranch addresses
    /// pointed to previous instruction memory locations.
    /// 
    /// **Solution**: Parse all lines first, then compile entire program as one unit.
    /// 
    /// ## 2. Address Back-patching Issues
    /// **Problem**: When IF/ELSE/THEN spans multiple lines, the compilation state
    /// (control stack) wasn't properly maintained across line boundaries.
    /// 
    /// **Solution**: Clear instruction memory and compile entire program in single pass,
    /// ensuring proper forward reference resolution.
    /// 
    /// ## 3. Stack Underflow in ZBranch
    /// **Root Cause**: ZBranch instruction was trying to pop condition from stack
    /// but the instruction pointer advancement logic was incorrect for non-zero conditions.
    /// 
    /// **Fixed in execute_instruction()**: ZBranch now properly advances IP when
    /// condition is non-zero (continue execution) vs zero (branch to target).
    /// 
    /// # Architecture Notes
    /// 
    /// This implementation follows the compilation model used in proven C implementations
    /// like libforth and cforth, where control structures are compiled to branch
    /// instructions with address back-patching rather than using interpretation-based
    /// skip_execution approaches.
    pub fn execute_program(&mut self, program: &str) -> ForthResult {
        // Start protection monitoring for this execution
        self.protection.start_execution();
        
        // CRITICAL BUG FIX: Compile entire program first, then execute as one unit
        // Previous line-by-line approach caused branch address conflicts between
        // different control structures in different lines
        
        // Clear any previous compilation state
        self.compiler.clear();
        
        // Parse entire program into elements
        let mut all_elements: Vec<crate::core::ParsedElement, 128> = Vec::new();
        for line in program.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('\\') {
                let line_elements = self.parser.parse_line(trimmed)?;
                for element in line_elements {
                    all_elements.push(element).map_err(|_| crate::ForthError::OutOfMemory)?;
                }
            }
        }
        
        // Compile entire program as one unit
        let start_addr = self.compiler.instruction_engine.here();
        self.compiler.compile_elements(&all_elements, &self.dictionary)?;
        
        // Execute entire program as one unit
        if self.compiler.instruction_engine.here() > start_addr {
            self.compiler.instruction_engine.ip = start_addr;
            self.execute_compiled_instructions()?;
        }
        
        Ok(())
    }

    /// Execute compiled instructions with proper Call handling
    fn execute_compiled_instructions(&mut self) -> ForthResult {
        use super::instruction::Instruction as CompileInstruction;
        
        while self.compiler.instruction_engine.ip < self.compiler.instruction_engine.instructions.len() {
            let instruction = self.compiler.instruction_engine.instructions[self.compiler.instruction_engine.ip].clone();
            
            match instruction {
                CompileInstruction::Call(index) => {
                    // Clone entry to avoid borrowing conflicts
                    if let Some(entry) = self.dictionary.get_entry(index).cloned() {
                        // Use ExecutionContext-based execution for Call instructions
                        self.execute_word_entry_with_context(&entry)?;
                    } else {
                        return Err(ForthError::CompileError(
                            heapless::String::try_from("Invalid word index in Call instruction").unwrap_or_default()
                        ));
                    }
                    self.compiler.instruction_engine.ip += 1;
                }
                CompileInstruction::DeferredCall(word_name) => {
                    // Clone entry to avoid borrowing conflicts
                    if let Some((_index, entry)) = self.dictionary.lookup(word_name.as_str()).map(|(i, e)| (i, e.clone())) {
                        // Use ExecutionContext-based execution for DeferredCall instructions
                        self.execute_word_entry_with_context(&entry)?;
                    } else {
                        return Err(ForthError::UnknownWord(word_name.clone()));
                    }
                    self.compiler.instruction_engine.ip += 1;
                }
                _ => {
                    // For other instructions, delegate to the executor with protection
                    // The executor's execute_instruction method correctly handles IP management for ALL instructions
                    let mut executor = ForthExecutor::new(&mut self.data_stack, &mut self.compiler.instruction_engine, &mut self.protection);
                    executor.execute_instruction(&instruction)?;
                    
                    // No additional IP management needed here - executor handles it correctly
                    // This was the critical bug: duplicate IP management caused infinite loops
                }
            }
        }
        Ok(())
    }

    /// Reset the VM to initial state
    pub fn reset(&mut self) {
        self.data_stack.clear();
        self.return_stack.clear();
        self.compiler.clear();
        self.output_buffer.clear();
        self.current_word = None;
        self.running = true;
        self.compilation_state = CompilationState::Interpreting;
        self.compiling_word = None;
        self.word_compile_control_stack.clear();
    }

    /// Stop the VM
    pub fn stop(&mut self) {
        self.running = false;
    }

    /// Set running state
    pub fn set_running(&mut self, running: bool) {
        self.running = running;
    }

    /// Check if VM is running
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Get current word being executed
    pub fn current_word(&self) -> Option<&str> {
        self.current_word.as_ref().map(|s| s.as_str())
    }

    /// Check if VM is in compilation mode
    pub fn is_compiling(&self) -> bool {
        matches!(self.compilation_state, CompilationState::Compiling)
    }

    /// Enter compilation mode for a new word
    pub fn start_compiling(&mut self, word_name: String<32>) -> ForthResult {
        if self.is_compiling() {
            return Err(ForthError::CompileError(
                heapless::String::try_from("Already compiling a word").unwrap_or_default()
            ));
        }
        self.compilation_state = CompilationState::Compiling;
        self.compiling_word = Some((word_name, Vec::new()));
        Ok(())
    }

    /// Exit compilation mode and add word to dictionary
    pub fn finish_compiling(&mut self) -> ForthResult {
        if !self.is_compiling() {
            return Err(ForthError::CompileError(
                heapless::String::try_from("Not in compilation mode").unwrap_or_default()
            ));
        }

        if let Some((word_name, instructions)) = self.compiling_word.take() {
            self.dictionary.add_compiled_word(word_name, instructions)?;
            self.compilation_state = CompilationState::Interpreting;
            self.word_compile_control_stack.clear();
            Ok(())
        } else {
            Err(ForthError::CompileError(
                heapless::String::try_from("No word being compiled").unwrap_or_default()
            ))
        }
    }

    /// Add instruction to current word being compiled
    pub fn add_to_compilation(&mut self, instruction: super::instruction::Instruction) -> ForthResult {
        if let Some((ref _name, ref mut instructions)) = self.compiling_word {
            instructions.push(instruction).map_err(|_| ForthError::OutOfMemory)?;
            Ok(())
        } else {
            Err(ForthError::CompileError(
                heapless::String::try_from("Not compiling a word").unwrap_or_default()
            ))
        }
    }

    /// Handle word definition starting with : WORDNAME
    fn handle_word_definition(&mut self, word_name: Token, remaining_elements: &[ParsedElement]) -> ForthResult {
        // Start compiling the new word
        let name = heapless::String::try_from(word_name.as_str())
            .map_err(|_| ForthError::CompileError(
                heapless::String::try_from("Word name too long").unwrap_or_default()
            ))?;
        
        self.start_compiling(name)?;
        
        // If there are more elements on the same line, compile them
        if !remaining_elements.is_empty() {
            self.handle_compilation_mode(remaining_elements)?;
        }
        
        Ok(())
    }
    
    /// Handle compilation mode - add elements to current word being compiled
    fn handle_compilation_mode(&mut self, elements: &[ParsedElement]) -> ForthResult {
        for element in elements {
            match element {
                ParsedElement::Word(word) => {
                    if word.as_str() == ";" {
                        // End compilation
                        self.add_to_compilation(super::instruction::Instruction::Return)?;
                        self.finish_compiling()?;
                        return Ok(());
                    } else {
                        // Handle control structure words during compilation
                        match word.to_uppercase().as_str() {
                            "IF" => {
                                // Emit ZBranch with placeholder address
                                let current_len = self.compiling_word.as_ref().map(|(_, code)| code.len()).unwrap_or(0);
                                self.add_to_compilation(super::instruction::Instruction::ZBranch(0))?;
                                
                                // Push control block for tracking
                                let control_block = super::instruction::CompileControlBlock::new_if(current_len);
                                self.word_compile_control_stack.push(control_block).map_err(|_| ForthError::OutOfMemory)?;
                            }
                            "THEN" => {
                                // Pop IF control block and patch ZBranch address
                                if let Some(control_block) = self.word_compile_control_stack.pop() {
                                    use super::instruction::CompileControlType;
                                    match control_block.kind {
                                        CompileControlType::If => {
                                            if let Some(zbranch_addr) = control_block.if_addr {
                                                let current_len = self.compiling_word.as_ref().map(|(_, code)| code.len()).unwrap_or(0);
                                                // Patch the ZBranch instruction
                                                if let Some((_, ref mut code)) = &mut self.compiling_word {
                                                    if let Some(instruction) = code.get_mut(zbranch_addr) {
                                                        *instruction = super::instruction::Instruction::ZBranch(current_len);
                                                    }
                                                }
                                            }
                                        }
                                        CompileControlType::Else => {
                                            if let Some(branch_addr) = control_block.else_addr {
                                                let current_len = self.compiling_word.as_ref().map(|(_, code)| code.len()).unwrap_or(0);
                                                // Patch the Branch instruction (from ELSE)
                                                if let Some((_, ref mut code)) = &mut self.compiling_word {
                                                    if let Some(instruction) = code.get_mut(branch_addr) {
                                                        *instruction = super::instruction::Instruction::Branch(current_len);
                                                    }
                                                }
                                            }
                                        }
                                        _ => {
                                            return Err(ForthError::CompileError(
                                                heapless::String::try_from("THEN without matching IF").unwrap_or_default()
                                            ));
                                        }
                                    }
                                } else {
                                    return Err(ForthError::CompileError(
                                        heapless::String::try_from("THEN without matching IF").unwrap_or_default()
                                    ));
                                }
                            }
                            "ELSE" => {
                                // Pop IF control block, emit Branch, and convert to ELSE
                                if let Some(mut control_block) = self.word_compile_control_stack.pop() {
                                    use super::instruction::CompileControlType;
                                    match control_block.kind {
                                        CompileControlType::If => {
                                            if let Some(zbranch_addr) = control_block.if_addr {
                                                let current_len = self.compiling_word.as_ref().map(|(_, code)| code.len()).unwrap_or(0);
                                                
                                                // Patch the ZBranch to point to after ELSE code
                                                let else_start = current_len + 1; // After the Branch instruction we're about to emit
                                                if let Some((_, ref mut code)) = &mut self.compiling_word {
                                                    if let Some(instruction) = code.get_mut(zbranch_addr) {
                                                        *instruction = super::instruction::Instruction::ZBranch(else_start);
                                                    }
                                                }
                                                
                                                // Emit unconditional branch for end of IF part
                                                self.add_to_compilation(super::instruction::Instruction::Branch(0))?;
                                                
                                                // Convert to ELSE control block
                                                control_block.to_else(current_len);
                                                self.word_compile_control_stack.push(control_block).map_err(|_| ForthError::OutOfMemory)?;
                                            }
                                        }
                                        _ => {
                                            return Err(ForthError::CompileError(
                                                heapless::String::try_from("ELSE without matching IF").unwrap_or_default()
                                            ));
                                        }
                                    }
                                } else {
                                    return Err(ForthError::CompileError(
                                        heapless::String::try_from("ELSE without matching IF").unwrap_or_default()
                                    ));
                                }
                            }
                            "DO" => {
                                self.add_to_compilation(super::instruction::Instruction::DoLoop)?;
                            }
                            "LOOP" => {
                                self.add_to_compilation(super::instruction::Instruction::Loop(0))?;
                            }
                            "+LOOP" => {
                                self.add_to_compilation(super::instruction::Instruction::PlusLoop(0))?;
                            }
                            "I" => {
                                self.add_to_compilation(super::instruction::Instruction::LoopIndex)?;
                            }
                            "J" => {
                                self.add_to_compilation(super::instruction::Instruction::OuterLoopIndex)?;
                            }
                            "K" => {
                                self.add_to_compilation(super::instruction::Instruction::ThirdLoopIndex)?;
                            }
                            "L" => {
                                self.add_to_compilation(super::instruction::Instruction::FourthLoopIndex)?;
                            }
                            "LEAVE" => {
                                self.add_to_compilation(super::instruction::Instruction::Leave)?;
                            }
                            "." => {
                                self.add_to_compilation(super::instruction::Instruction::Print)?;
                            }
                            "DROP" => {
                                self.add_to_compilation(super::instruction::Instruction::Drop)?;
                            }
                            "CR" => {
                                self.add_to_compilation(super::instruction::Instruction::PrintNewline)?;
                            }
                            _ => {
                                // Add word call to compilation
                                if let Some((index, _)) = self.dictionary.lookup(word) {
                                    self.add_to_compilation(super::instruction::Instruction::Call(index))?;
                                } else {
                                    // Use deferred call for forward references (like recursion)
                                    let word_name = heapless::String::try_from(word.as_str())
                                        .map_err(|_| ForthError::CompileError(
                                            heapless::String::try_from("Word name too long").unwrap_or_default()
                                        ))?;
                                    self.add_to_compilation(super::instruction::Instruction::DeferredCall(word_name))?;
                                }
                            }
                        }
                    }
                }
                ParsedElement::Number(n) => {
                    self.add_to_compilation(super::instruction::Instruction::Literal(*n))?;
                }
                ParsedElement::String(_) => {
                    // TODO: Handle string literals in compilation
                }
                ParsedElement::Comment(_) => {
                    // Ignore comments
                }
            }
        }
        Ok(())
    }

    /// Execute a compiled word iteratively to prevent stack overflow
    /// 
    /// This replaces execute_compiled_word_recursive to fix the critical stack overflow issue.
    /// Uses an explicit call stack instead of system stack recursion.
    #[allow(dead_code)]
    fn execute_compiled_word_iteratively(&mut self, code: &[super::instruction::Instruction], word_name: Option<String<32>>) -> ForthResult {
        use super::{ExecutionContext, ExecutionFrame};
        
        let mut execution_context = ExecutionContext::new();
        
        // Convert code slice to Vec for ExecutionFrame
        let mut instructions = Vec::new();
        for instruction in code.iter() {
            instructions.push(instruction.clone()).map_err(|_| ForthError::OutOfMemory)?;
        }
        
        // Start with initial frame
        let initial_frame = ExecutionFrame::new(instructions, word_name);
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
                    super::instruction::Instruction::Literal(value) => {
                        self.data_stack.push(value)?;
                        if let Some(current_frame) = execution_context.current_frame_mut() {
                            current_frame.advance();
                        }
                    }
                    super::instruction::Instruction::Call(call_index) => {
                        // Handle call by pushing new frame instead of recursion
                        self.handle_call_iteratively(call_index, &mut execution_context)?;
                        if let Some(current_frame) = execution_context.current_frame_mut() {
                            current_frame.advance();
                        }
                    }
                    super::instruction::Instruction::DeferredCall(word_name) => {
                        // Handle deferred call by pushing new frame
                        self.handle_deferred_call_iteratively(&word_name, &mut execution_context)?;
                        if let Some(current_frame) = execution_context.current_frame_mut() {
                            current_frame.advance();
                        }
                    }
                    super::instruction::Instruction::Return => {
                        // Pop current frame (function return)
                        execution_context.pop_frame();
                    }
                    _ => {
                        // Handle other instructions with existing logic
                        self.execute_single_instruction(&instruction)?;
                        if let Some(current_frame) = execution_context.current_frame_mut() {
                            current_frame.advance();
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Execute word entry using the same instruction engine to avoid context isolation
    fn execute_word_entry_with_context(&mut self, entry: &crate::core::WordEntry) -> ForthResult {
        match entry {
            crate::core::WordEntry::Primitive { func, .. } => {
                // Execute primitive directly
                func(self)?;
            }
            crate::core::WordEntry::Compiled { code, .. } => {
                // For compiled words, append to current instruction engine instead of creating new context
                
                // Save current state  
                let saved_instructions = self.compiler.instruction_engine.instructions.clone();
                let saved_ip = self.compiler.instruction_engine.ip;
                
                // Clear and set up for the called word
                self.compiler.instruction_engine.instructions.clear();
                self.compiler.instruction_engine.ip = 0;
                
                // Add the called word's instructions
                for instruction in code.iter() {
                    self.compiler.instruction_engine.instructions.push(instruction.clone())
                        .map_err(|_| ForthError::OutOfMemory)?;
                }
                
                // Execute the called word
                let result = self.execute_compiled_instructions();
                
                // Restore previous state
                self.compiler.instruction_engine.instructions = saved_instructions;
                self.compiler.instruction_engine.ip = saved_ip;
                
                result?;
            }
            crate::core::WordEntry::Constant { value } => {
                self.data_stack.push(*value)?;
            }
            crate::core::WordEntry::Variable { .. } => {
                return Err(ForthError::CompileError(
                    String::try_from("Variable references not yet implemented").unwrap_or_default()
                ));
            }
        }
        Ok(())
    }

    /// Unified word execution handler for iterative execution
    /// 
    /// This consolidates the logic for executing word entries, whether from
    /// Call instructions (by index) or DeferredCall instructions (by name).
    #[allow(dead_code)]
    fn execute_word_entry(&mut self, entry: &crate::core::WordEntry, 
                         execution_context: Option<&mut ExecutionContext>) -> ForthResult {
        match entry {
            crate::core::WordEntry::Primitive { func, .. } => {
                // Execute primitive directly
                func(self)?;
            }
            crate::core::WordEntry::Compiled { code, .. } => {
                if let Some(ctx) = execution_context {
                    // Push new frame for iterative execution
                    let mut instructions = Vec::new();
                    for instruction in code.iter() {
                        instructions.push(instruction.clone()).map_err(|_| ForthError::OutOfMemory)?;
                    }
                    let word_name = String::try_from("compiled_word").unwrap_or_default();
                    let new_frame = ExecutionFrame::new(instructions, Some(word_name));
                    ctx.push_frame(new_frame)?;
                } else {
                    // Direct execution without context (fallback)
                    self.execute_compiled_word_iteratively(code, Some(
                        String::try_from("compiled_word").unwrap_or_default()
                    ))?;
                }
            }
            crate::core::WordEntry::Constant { value } => {
                self.data_stack.push(*value)?;
            }
            crate::core::WordEntry::Variable { .. } => {
                return Err(ForthError::CompileError(
                    String::try_from("Variable references not yet implemented").unwrap_or_default()
                ));
            }
        }
        Ok(())
    }

    /// Handle word calls iteratively by pushing execution frames
    #[allow(dead_code)]
    fn handle_call_iteratively(&mut self, call_index: usize, execution_context: &mut ExecutionContext) -> ForthResult {
        // Clone entry to avoid borrowing conflicts
        if let Some(entry) = self.dictionary.get_entry(call_index).cloned() {
            self.execute_word_entry(&entry, Some(execution_context))
        } else {
            Err(ForthError::UnknownWord(
                String::try_from("Invalid call index").unwrap_or_default()
            ))
        }
    }
    
    /// Handle deferred word calls iteratively by pushing execution frames
    #[allow(dead_code)]
    fn handle_deferred_call_iteratively(&mut self, word_name: &String<32>, execution_context: &mut ExecutionContext) -> ForthResult {
        // Clone entry to avoid borrowing conflicts
        if let Some((_index, entry)) = self.dictionary.lookup(word_name.as_str()).map(|(i, e)| (i, e.clone())) {
            self.execute_word_entry(&entry, Some(execution_context))
        } else {
            Err(ForthError::UnknownWord(word_name.clone()))
        }
    }
    
    /// Execute a single instruction (helper for iterative execution)
    #[allow(dead_code)]
    fn execute_single_instruction(&mut self, instruction: &super::instruction::Instruction) -> ForthResult {
        match instruction {
            super::instruction::Instruction::Drop => {
                self.data_stack.drop()
            }
            super::instruction::Instruction::Print => {
                if let Ok(value) = self.data_stack.pop() {
                    self.output_buffer.push_str(&value.to_string()).map_err(|_| ForthError::OutOfMemory)?;
                    self.output_buffer.push(' ').map_err(|_| ForthError::OutOfMemory)?;
                }
                Ok(())
            }
            super::instruction::Instruction::PrintNewline => {
                self.output_buffer.push('\n').map_err(|_| ForthError::OutOfMemory)
            }
            _ => {
                // For other instructions, return OK for now
                // TODO: Implement remaining instruction types
                Ok(())
            }
        }
    }

    // execute_compiled_word_recursive removed - replaced with execute_compiled_word_iteratively

    /// Get system information
    pub fn system_info(&self) -> SystemInfo {
        SystemInfo {
            stack_depth: self.data_stack.depth(),
            return_stack_depth: self.return_stack.depth(),
            dictionary_size: self.dictionary.word_count(),
            compilation_state: self.compilation_state,
            running: self.running,
        }
    }

    /// Get stack contents for debugging
    pub fn stack_contents(&self) -> Vec<i32, 64> {
        self.data_stack.contents()
    }

    /// Output handling
    pub fn output(&mut self, text: &str) {
        // Try to append to buffer, ignore if full
        let _ = self.output_buffer.push_str(text);
    }

    /// Get current output buffer
    pub fn get_output(&self) -> &str {
        &self.output_buffer
    }

    /// Clear output buffer
    pub fn clear_output(&mut self) {
        self.output_buffer.clear();
    }

    /// Flush output buffer
    pub fn flush_output(&mut self) {
        // For now, just clear - in full implementation would actually output
        self.output_buffer.clear();
    }

    /// Access to data stack (for primitives)
    pub fn data_stack(&mut self) -> &mut DataStack {
        &mut self.data_stack
    }

    /// Access to return stack (for primitives)
    pub fn return_stack(&mut self) -> &mut ReturnStack {
        &mut self.return_stack
    }

    /// Access to dictionary (for primitives)
    pub fn dictionary(&mut self) -> &mut Dictionary {
        &mut self.dictionary
    }
}

impl VmInterface for ForthVM {
    fn push(&mut self, value: i32) -> ForthResult {
        self.data_stack.push(value)
    }
    
    fn pop(&mut self) -> ForthResult<i32> {
        self.data_stack.pop()
    }
    
    fn peek(&self) -> ForthResult<i32> {
        self.data_stack.peek()
    }
    
    fn stack_depth(&self) -> usize {
        self.data_stack.depth()
    }
    
    fn clear_stack(&mut self) {
        self.data_stack.clear();
    }
    
    fn data_stack(&mut self) -> &mut DataStack {
        &mut self.data_stack
    }
    
    fn return_stack(&mut self) -> &mut ReturnStack {
        &mut self.return_stack
    }
    
    fn dictionary(&mut self) -> &mut Dictionary {
        &mut self.dictionary
    }
    
    fn output(&mut self, text: &str) {
        // Try to append to buffer, ignore if full
        let _ = self.output_buffer.push_str(text);
    }
    
    fn set_running(&mut self, running: bool) {
        self.running = running;
    }
    
    fn is_compiling(&self) -> bool {
        matches!(self.compilation_state, CompilationState::Compiling)
    }
    
    fn add_to_compilation(&mut self, instruction: super::instruction::Instruction) -> ForthResult {
        if let Some((ref _name, ref mut instructions)) = self.compiling_word {
            instructions.push(instruction).map_err(|_| ForthError::OutOfMemory)?;
            Ok(())
        } else {
            Err(ForthError::CompileError(
                heapless::String::try_from("Not compiling a word").unwrap_or_default()
            ))
        }
    }
    
    fn finish_compiling(&mut self) -> ForthResult {
        if !self.is_compiling() {
            return Err(ForthError::CompileError(
                heapless::String::try_from("Not in compilation mode").unwrap_or_default()
            ));
        }

        if let Some((word_name, instructions)) = self.compiling_word.take() {
            self.dictionary.add_compiled_word(word_name, instructions)?;
            self.compilation_state = CompilationState::Interpreting;
            self.word_compile_control_stack.clear();
            Ok(())
        } else {
            Err(ForthError::CompileError(
                heapless::String::try_from("No word being compiled").unwrap_or_default()
            ))
        }
    }
    
    fn execute_program(&mut self, program: &str) -> ForthResult {
        // Start protection monitoring for this execution
        self.protection.start_execution();
        
        // Process line by line to handle word definitions properly
        // This is different from the main execute_program method
        for line in program.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('\\') {
                self.execute_line(trimmed)?;
            }
        }
        
        Ok(())
    }
}

impl Default for ForthVM {
    /// Create a default ForthVM without primitive initialization
    /// 
    /// # Implementation Notes
    /// 
    /// The default implementation uses `new_minimal()` instead of `new()` to ensure
    /// that default construction never fails due to stack overflow during primitive
    /// initialization. This provides a safer default behavior for library users.
    /// 
    /// Default configuration includes development-level protection settings for safety.
    /// 
    /// # Usage Pattern
    /// 
    /// ```rust
    /// // Safe default construction - no primitives loaded, protection enabled
    /// let mut vm = ForthVM::default();
    /// 
    /// // Add primitives manually when needed
    /// // init_primitives(&mut vm)?;  // Currently causes stack overflow
    /// 
    /// // Or create minimal VM explicitly with custom protection
    /// let mut vm_minimal = ForthVM::new_minimal_with_protection(ProtectionConfig::embedded());
    /// ```
    /// 
    /// # Rationale
    /// 
    /// This design follows Rust's convention that `Default::default()` should never
    /// panic or fail, providing a predictable and safe way to create instances.
    /// Protection is enabled by default to ensure safety in all environments.
    fn default() -> Self {
        Self::new_minimal()
    }
}
