# rForth Technical Architecture

**Version**: 1.2.0  
**Last Updated**: 2025-09-28  
**Scope**: Core architecture, execution engine, and system design  

## Executive Summary

This document consolidates all technical architecture documentation for rForth, including core system design, execution architecture, circular dependency resolutions, and stack safety analysis.

## Table of Contents

1. [Core Architecture Overview](#core-architecture-overview)
2. [Execution Architecture](#execution-architecture)
3. [Stack Safety and Overflow Resolution](#stack-safety-and-overflow-resolution)
4. [Circular Dependency Resolution](#circular-dependency-resolution)
5. [File Organization](#file-organization)
6. [Technical Debt](#technical-debt)

## Core Architecture Overview

rForth implements a virtual machine architecture designed for embedded systems, particularly ESP32 microcontrollers. The system follows a layered approach:

### System Layers

```
┌─────────────────────────────────────┐
│           Application Layer         │
├─────────────────────────────────────┤
│        Forth Language Layer         │
├─────────────────────────────────────┤
│         Virtual Machine Layer       │
├─────────────────────────────────────┤
│       Hardware Abstraction Layer   │
└─────────────────────────────────────┘
```

### Core Components

- **ForthVM**: Main virtual machine coordinating all subsystems
- **Dictionary**: Word storage and lookup with heap-based collections
- **DataStack**: Primary operand stack for Forth operations
- **Compiler**: Converts Forth source to instruction sequences
- **Executor**: Iterative instruction execution engine
- **Parser**: Tokenizes and parses Forth source code

## Execution Architecture

### Iterative Execution Model

The execution architecture uses an explicit call stack to prevent stack overflow:

```rust
pub struct ExecutionContext {
    call_stack: Vec<ExecutionFrame, MAX_CALL_DEPTH>,
    current_frame: Option<ExecutionFrame>,
    call_depth: usize,
}

pub struct ExecutionFrame {
    instructions: Vec<CompileInstruction, 128>,
    ip: usize,
    word_name: Option<String<32>>,
}
```

### Key Features

- **Stack Overflow Prevention**: Maximum call depth of 16 levels
- **Iterative Processing**: No recursive function calls in execution
- **Frame Management**: Explicit push/pop of execution contexts
- **Instruction Pointer Management**: Proper IP advancement for all instruction types

### Instruction Set

```rust
pub enum Instruction {
    Literal(i32),
    Call(usize),
    DeferredCall(String<32>),  // For recursive word resolution
    Branch(usize),
    ZBranch(usize),
    DoLoop,
    Loop(usize),
    PlusLoop(usize),
    Return,
    // ... additional instructions
}
```

## Stack Safety and Overflow Resolution

### Problem Analysis

The original implementation suffered from stack overflow due to:
- Recursive word execution
- Deep call chains in control structures
- Lack of call depth limits

### Solution Implementation

1. **Iterative Execution Engine**: Replaced recursive calls with explicit frame management
2. **Call Depth Limiting**: Maximum 16 levels of nesting
3. **Proper IP Management**: Fixed ZBranch instruction pointer handling
4. **Stack Monitoring**: Track maximum call depth reached

### Critical Fixes

#### ZBranch Instruction Pointer Management

**Previous Bug**: ZBranch only set IP when condition was zero, causing incorrect execution flow.

**Solution**: ZBranch now explicitly manages IP in both cases:
```rust
if condition == 0 {
    self.instruction_engine.ip = *addr;  // Branch taken
} else {
    self.instruction_engine.ip += 1;     // Continue to next
}
```

### Performance Characteristics

- **Memory Usage**: Fixed 128 instructions per frame
- **Call Overhead**: O(1) frame push/pop operations
- **Maximum Nesting**: 16 levels (configurable)
- **Stack Space**: ~2KB for maximum nesting

## Circular Dependency Resolution

### Problem Analysis

Circular dependencies existed between:
- `ForthVM` and `Dictionary`
- `Compiler` and `Primitives`
- Test modules and core implementations

### Solution: Trait-Based Interface

```rust
pub trait PrimitiveExecutor {
    fn execute_primitive(&mut self, primitive: PrimitiveType) -> ForthResult;
    fn get_primitive_by_name(&self, name: &str) -> Option<PrimitiveType>;
}
```

### Key Improvements

1. **Dependency Injection**: VM implements traits consumed by dictionary
2. **Interface Segregation**: Separate concerns through focused traits
3. **Testability**: Mock implementations for unit testing
4. **Maintainability**: Clear boundaries between modules

## File Organization

### Source Structure

```
src/
├── core/              # Core Forth implementation
│   ├── dictionary.rs  # Word storage and lookup
│   ├── parser.rs      # Source code parsing
│   ├── primitives.rs  # Built-in word implementations
│   ├── stack.rs       # Data stack implementation
│   ├── instruction.rs # Instruction definitions
│   └── vm/           # Virtual machine components
│       ├── machine.rs    # Main VM coordinator
│       ├── compiler.rs   # Source-to-instruction compiler
│       ├── executor.rs   # Instruction execution engine
│       └── instruction.rs # VM-specific instruction handling
├── hal/              # Hardware abstraction
│   ├── traits.rs     # HAL trait definitions
│   └── native.rs     # Native platform implementation
└── interfaces.rs     # Cross-module trait definitions
```

### Documentation Structure

- **TECHNICAL_ARCHITECTURE.md**: This document (core technical details)
- **USER_GUIDE.md**: User-facing documentation and reference
- **DEVELOPMENT_GUIDE.md**: Development, testing, and contribution guide
- **DEPLOYMENT_GUIDE.md**: ESP32 deployment and production guidance

## Technical Debt

### Current Issues (Non-Critical)

1. **Test Dependencies**: Some integration tests depend on specific module arrangements
2. **Documentation Versioning**: Internal version tracking needs systematization
3. **Performance Optimization**: Potential improvements in instruction dispatch

### Mitigation Strategy

- Regular architecture reviews
- Automated dependency analysis
- Performance benchmarking suite
- Documentation version automation

## Change Log

### Version 1.2.0 (2025-09-28)
- Consolidated architecture documentation
- Added comprehensive execution architecture details
- Documented circular dependency resolution
- Integrated stack safety analysis

### Version 1.1.0 (2025-09-28)
- Implemented iterative execution engine
- Resolved stack overflow issues
- Fixed ZBranch instruction pointer management
- Added call depth monitoring

### Version 1.0.0 (2025-09-28)
- Initial production-ready architecture
- Core VM implementation complete
- Dictionary and primitive systems operational
- Basic word definition and execution working

---

*TECHNICAL_ARCHITECTURE.md - Version 1.2.0 - Updated: 2025-09-28 - Consolidated technical architecture, execution architecture, stack safety, and circular dependency documentation*
