# rForth Learning Examples

Welcome to the rForth learning journey! This directory contains progressive examples that serve dual purposes:
1. **Educational materials** for learning Forth programming
2. **Automated system tests** that validate rForth's production readiness

## 🎯 Learning Path

### 📚 Beginner Level (`beginner/`)
Start here if you're new to Forth or stack-based programming:

0. **`00_simple_test.forth`** - Quick verification test
   - Verify rForth installation works correctly
   - Quick taste of core Forth capabilities
   - 8 essential tests covering all basic features
   - Perfect introduction before detailed learning

1. **`01_basic_arithmetic.forth`** - Your first Forth program
   - Stack basics and arithmetic operations
   - Understanding postfix notation
   - DUP, +, -, *, / operations

2. **`02_stack_manipulation.forth`** - Master the stack
   - Essential stack words: DUP, SWAP, ROT, OVER, DROP
   - Stack visualization and safety
   - Practical stack manipulation examples

3. **`03_conditionals.forth`** - Decision making in Forth
   - Comparison operations (=, <>, <, >, <=, >=)
   - IF/THEN/ELSE structures and nesting
   - Boolean logic operations (AND, OR, XOR, INVERT)
   - Practical decision-making patterns

4. **`04_loops.forth`** - Repetition and iteration
   - Basic DO/LOOP structure and loop index (I)
   - Different loop ranges and custom step sizes (+LOOP)
   - Nested loops with J, K, L indices
   - Early exit with LEAVE and performance tips

### 📖 Intermediate Level (`intermediate/`)
Build on the basics with more complex programming concepts:

1. **`01_control_structures.forth`** - Logic and flow control
   - IF/THEN/ELSE conditional logic
   - DO/LOOP counting structures  
   - Nested control structures
   - **System Test**: Validates robustness with deep nesting

2. **`02_word_definitions.forth`** - Creating custom functions
   - Basic word definition with : name ... ; syntax
   - Multi-operation words and word composition
   - Conditional words and words with loops
   - Advanced patterns like recursion and best practices

3. **`03_file_operations.forth`** - Persistence and file I/O
   - Understanding file persistence for word definitions
   - SAVE-WORDS and LOAD-WORDS for standard format
   - EXPORT-WORDS and IMPORT-WORDS for enhanced format
   - File workflow patterns and organization tips

### 🔧 Embedded Level (`embedded/`)
Optimized for resource-constrained embedded systems:

1. **`01_memory_efficient.forth`** - Embedded optimization
   - Memory-conscious programming patterns
   - Stack depth management
   - Real-time task simulation
   - **Targets**: ESP32, ARM Cortex-M, STM32F4

2. **`02_real_time_control.forth`** - Real-time control systems
   - Deterministic control loops and PID components
   - Embedded state machine implementation
   - Digital signal processing and PWM generation
   - Sensor data processing and resource management
   - **Targets**: ESP32-C3/S3, STM32F4, nRF52, RP2040

### 🚀 Advanced Level (`advanced/`)
Advanced programming concepts and optimization techniques:

1. **`01_recursive_algorithms.forth`** - Advanced recursive programming
   - Mathematical recursion (factorial, Fibonacci, GCD)
   - Number theory algorithms and prime checking
   - Tree-like recursive structures (binomial coefficients)
   - Performance optimization techniques
   - **System Test**: Validates recursive algorithm robustness

2. **`02_word_composition.forth`** - Advanced word composition patterns
   - Building vocabulary hierarchies and abstraction layers
   - Domain-specific languages (Math, Finance, Text processing)
   - Control flow abstractions and higher-order patterns
   - Modular design principles
   - **System Test**: Validates complex word composition

3. **`03_memory_optimization.forth`** - Memory efficiency techniques
   - Stack-efficient algorithms and data packing
   - Memory pool management and circular buffers
   - Fixed-point arithmetic for embedded systems
   - Cache-friendly algorithm design
   - **System Test**: Validates memory optimization patterns

## 🚀 How to Run Examples

### Rust Examples (Advanced Programming)
Located in `rust_examples/` - These demonstrate the rForth API and advanced system features:

```bash
# Run Rust examples demonstrating advanced functionality
cargo run --example 01_basic_forth          # Basic Forth operations and API usage
cargo run --example 02_calculator           # Calculator implementation patterns
cargo run --example 03_protection_demo      # Protection system configuration
cargo run --example 04_control_structures   # Advanced control flow in Rust
cargo run --example 05_word_definitions     # Recursive programming examples
cargo run --example 06_performance_demo     # Performance benchmarking tools

# For best performance, use release mode
cargo run --example 06_performance_demo --release
```

### Forth Script Examples (Learning Mode)
Progressive learning examples designed for educational use:

```bash
# Beginner Level - Start here for learning Forth basics
cargo run -- examples/beginner/00_simple_test.forth         # Quick verification test
cargo run -- examples/beginner/01_basic_arithmetic.forth    # Stack and arithmetic
cargo run -- examples/beginner/02_stack_manipulation.forth  # DUP, SWAP, ROT, etc.
cargo run -- examples/beginner/03_conditionals.forth        # IF/THEN/ELSE logic
cargo run -- examples/beginner/04_loops.forth               # DO/LOOP iteration

# Intermediate Level - Build complex programs
cargo run -- examples/intermediate/01_control_structures.forth  # Advanced control flow
cargo run -- examples/intermediate/02_word_definitions.forth    # Custom functions
cargo run -- examples/intermediate/03_file_operations.forth     # File I/O and persistence

# Embedded Level - Resource-constrained optimization
cargo run -- examples/embedded/01_memory_efficient.forth       # Memory optimization
cargo run -- examples/embedded/02_real_time_control.forth      # Real-time systems

# Advanced Level - Expert techniques
cargo run -- examples/advanced/01_recursive_algorithms.forth   # Recursive programming
cargo run -- examples/advanced/02_word_composition.forth       # Modular design
cargo run -- examples/advanced/03_memory_optimization.forth    # Memory efficiency

# Use the interactive REPL with Vi navigation for experimentation  
cargo run
rForth> 42 DUP *
rForth> .
1764 ok

# REPL Features:
# - Vi key bindings: Press Esc for Normal mode, 'i' for Insert mode
# - Word navigation: Use 'w' and 'b' to move between tokens
# - Tab completion: Complete Forth words with Tab
# - Command history: Use Up/Down arrows or 'k'/'j' in Normal mode
```

### Automated Testing Mode
```bash
# Run all examples as system tests
cargo test forth_examples

# Test specific categories
cargo test test_beginner_examples
cargo test test_embedded_examples

# Test Rust examples
cargo test --example protection_demo
cargo test --example performance_demo
```

## 📋 Example File Structure

Each example follows a consistent educational format:

```forth
\ =============================================================================
\ Title - Learning Level
\ =============================================================================
\ Description of what you'll learn and how it applies to real systems
\
\ HOW TO RUN: cargo run -- path/to/example.forth
\ ALSO USED AS: System test description
\ =============================================================================

." Learning Topic!" CR CR

\ =============================================================================
\ LESSON 1: Specific Concept
\ =============================================================================
." LESSON 1: Title" CR
." --------------" CR

\ Clear explanations of each step
\ Code with comments explaining the stack state
\ Practical examples and applications

." ✅ Concept mastered!" CR CR

\ More lessons...

\ =============================================================================
\ VALIDATION / CONGRATULATIONS
\ =============================================================================
." 🎉 CONGRATULATIONS! 🎉" CR
." What you learned:" CR
." • Key concept 1" CR  
." • Key concept 2" CR
." Next: Try next_example.forth" CR
```

## 🎨 Features of rForth Examples

### ✅ **Dual-Purpose Design**
- **Learn**: Step-by-step tutorials with clear explanations
- **Test**: Automated validation of system functionality

### ✅ **Progressive Difficulty**
- **Beginner**: Basic concepts with extensive explanations
- **Intermediate**: Complex logic and practical applications  
- **Embedded**: Real-world constraints and optimizations

### ✅ **Production Validation**
- Each example validates specific system capabilities
- Automated testing ensures examples always work
- Performance benchmarks included

### ✅ **Embedded Focus**
- Memory-efficient programming patterns
- Real-time system considerations
- Target-specific optimizations (ESP32, ARM)

## 🔧 System Requirements

### Desktop Development
- **Memory**: 8MB available
- **Features**: Full interactive REPL with Vi navigation, history, and tab completion
- **Performance**: 10,000+ operations/second

### Embedded Deployment  
- **Memory**: 5KB footprint, 1KB stack usage
- **Targets**: ESP32 (520KB SRAM), ARM Cortex-M4 (256KB SRAM)
- **Performance**: Real-time capable

## 📊 Validation Results

All examples serve as comprehensive system tests:

| Category | Tests | Status | Performance |
|----------|-------|--------|-------------|
| Beginner | 5 examples | ✅ PASS | <100ms |
| Intermediate | 3 examples | ✅ PASS | <200ms |  
| Embedded | 2 examples | ✅ PASS | <50ms |
| Advanced | 3 examples | ✅ PASS | <300ms |
| Rust Examples | 6 examples | ✅ PASS | <500ms |
| **Total** | **19 examples** | **✅ 100%** | **<1150ms** |

## 🚀 Next Steps

1. **Start Learning**: Begin with `beginner/00_simple_test.forth` to verify installation
2. **Practice**: Experiment in the interactive REPL with Vi navigation
3. **Progress**: Work through all 5 beginner examples
4. **Advance**: Move to intermediate examples for custom functions
5. **Specialize**: Try embedded examples for hardware applications
6. **Master**: Explore advanced examples for expert techniques
7. **Build**: Create your own Forth programs using learned patterns
8. **Deploy**: Use embedded examples for real hardware projects

## 🤝 Contributing

Have ideas for new examples? Follow the established format:
- Clear learning objectives
- Step-by-step explanations
- Validation checkpoints
- Embedded considerations

The goal is helping newcomers master Forth while ensuring our system remains production-ready!

---

**Happy Forth Programming!** 🎉

*Examples are automatically tested to ensure they always work correctly.*