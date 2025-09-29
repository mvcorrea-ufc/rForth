//! Virtual Machine module for Forth
//!
//! This module contains all VM-specific components organized in a clean hierarchy:
//! - `machine`: Main ForthVM orchestration and public API
//! - `compiler`: Control structure compilation to instruction sequences
//! - `executor`: Instruction execution engine with proper IP management  
//! - `instruction`: Instruction definitions, engine, and control blocks
//!
//! # Architecture Benefits
//!
//! This modular organization provides several advantages:
//! 1. **Clear separation of concerns**: Each module has a specific responsibility
//! 2. **Maintainable codebase**: No single file exceeds reasonable size limits
//! 3. **Logical grouping**: VM-specific code is contained within vm/ module
//! 4. **Reusable components**: Core modules (stack, dictionary, parser) remain independent
//!
//! # Module Dependencies
//!
//! ```text
//! machine.rs (ForthVM)
//!   ├── compiler.rs (ForthCompiler)
//!   │   └── instruction.rs (InstructionEngine, ControlBlocks)
//!   └── executor.rs (ForthExecutor)
//!       └── instruction.rs (Instruction execution)
//! ```

pub mod instruction;
pub mod compiler;
pub mod executor;
pub mod optimizer;
pub mod machine;

// Re-export main VM and supporting types
pub use machine::{ForthVM, SystemInfo, CompilationState};
pub use compiler::ForthCompiler;
pub use executor::{ForthExecutor, ExecutionFrame, ExecutionContext};
pub use optimizer::InstructionOptimizer;
pub use instruction::{
    Instruction as CompileInstruction, 
    InstructionEngine, 
    CompileControlBlock, 
    CompileControlType, 
    InstructionMemory,
    LoopContext
};
