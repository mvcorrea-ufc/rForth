# rForth Development Guide

**Version**: 1.3.0  
**Last Updated**: 2025-09-28  
**Scope**: Development workflow, testing procedures, and contribution guidelines  

## Table of Contents

1. [Development Environment Setup](#development-environment-setup)
2. [Testing Procedures](#testing-procedures)
3. [Architecture Guidelines](#architecture-guidelines)
4. [Contribution Workflow](#contribution-workflow)
5. [Testing Guide](#testing-guide)
6. [File Organization](#file-organization)

## Development Environment Setup

### Prerequisites

- Rust 1.70+
- Cargo
- Git

### Quick Start

```bash
# Clone and build
git clone <repository>
cd rForth
cargo build

# Run interactive REPL with Vi navigation
cargo run
# Note: Uses Vi key bindings - press Esc for Normal mode, 'i' for Insert mode

# Run tests
cargo test

# Interactive REPL
cargo run

# Run Forth file
cargo run -- -f examples/test.forth
```

### Development Commands

```bash
# Essential testing
cargo test                                   # Unit tests
cargo run --bin comprehensive_test_suite    # Full integration tests

# Key feature tests  
cargo run --bin test_factorial              # Recursive algorithms
cargo run --bin test_file_io                # File I/O system
cargo run --bin test_k_l_indices           # Deep loop nesting

# Development workflow
cargo fmt && cargo clippy && cargo test     # Pre-commit checks

# Performance testing
cargo bench                                 # Run benchmarks
```

### Code Style

- Use `cargo fmt` for formatting
- Use `cargo clippy` for linting
- Follow Rust naming conventions
- Document public APIs
- Add comprehensive tests

## Testing Procedures

### Test Organization

| Directory | Purpose | Contents | Language | 
|-----------|---------|----------|----------|
| `/tests/` | **Unit Tests** | Core functionality | Rust |
| `/tests/forth/` | **Integration Tests** | Forth programs | Forth |
| `/benches/` | **Performance** | Benchmarks | Rust |
| `/samples/` | **User Output** | Generated files | Forth |

### Test Categories

#### 1. Core Runtime Tests
```bash
cargo test stack
cargo test dictionary
cargo test parser
```

#### 2. Algorithm Tests
```bash
cargo run --bin test_factorial
cargo run --bin test_fibonacci
```

#### 3. I/O Tests
```bash
cargo run --bin test_file_io
cargo run --bin test_string_handling
```

#### 4. Control Flow Tests
```bash
cargo run --bin test_if_then_else
cargo run --bin test_do_loops
```

#### 5. Stress Tests
```bash
cargo run --bin test_deep_nesting
cargo run --bin test_memory_limits
```

### Comprehensive Testing Guide

#### Unit Testing Strategy

**Test Coverage Requirements:**
- All public functions must have tests
- Error conditions must be tested
- Edge cases must be covered
- Performance-critical code needs benchmarks

**Test Structure:**
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_basic_functionality() {
        // Arrange
        let mut vm = ForthVM::new();
        
        // Act
        let result = vm.interpret("42 DUP +");
        
        // Assert
        assert!(result.is_ok());
        assert_eq!(vm.data_stack.pop().unwrap(), 84);
    }
}
```

#### Integration Testing

**Forth Test Files** (`tests/forth/`):
```forth
\ test_arithmetic_comprehensive.forth
42 17 +         \ Expected: 59
100 25 -        \ Expected: 75
6 7 *           \ Expected: 42
```

**Test Execution:**
```bash
# Run all Forth tests
find tests/forth -name "*.forth" -exec cargo run -- -f {} \;

# Run specific test category
cargo run -- -f tests/forth/test_arithmetic_comprehensive.forth
```

#### Stress Testing Procedures

**Memory Limits:**
```forth
\ Test maximum word definitions
: TEST-WORD-1 42 ;
: TEST-WORD-2 17 ;
\ ... (up to MAX_WORDS limit)
```

**Deep Nesting:**
```forth
\ Test maximum control structure nesting
: DEEP-IF ( n -- )
  DUP 0 > IF
    DUP 1 > IF
      DUP 2 > IF
        \ ... (up to safe limits)
      THEN
    THEN
  THEN ;
```

**Recursive Depth:**
```forth
\ Test maximum recursion depth (16 levels)
: DEEP-RECURSION ( n -- )
  DUP 0 > IF
    1- DEEP-RECURSION
  THEN ;

16 DEEP-RECURSION  \ Should work
17 DEEP-RECURSION  \ Should fail gracefully
```

#### Performance Testing

**Benchmark Categories:**
- Stack operations (push/pop/manipulation)
- Arithmetic operations
- Word definition and lookup
- Control structure execution
- Memory allocation

**Running Benchmarks:**
```bash
cargo bench
cargo bench --bench stack_benchmarks
```

### Error Handling Validation

**Stack Underflow:**
```forth
DROP        \ Should fail with empty stack
```

**Stack Overflow:**
```forth
\ Fill stack to capacity and test overflow
```

**Invalid Operations:**
```forth
0 /         \ Division by zero
UNKNOWN-WORD \ Undefined word
```

### Production Readiness Testing

#### Comprehensive Integration Test Suite

rForth includes a comprehensive integration test suite that validates production readiness across multiple dimensions with **7 major test categories** and over **50 individual test functions** covering real-world applications, standard compliance, performance, and production validation.

**Test Categories:**

1. **Mathematical Algorithms** (`mathematical_algorithms.rs`)
   - Factorial computation (iterative and recursive)
   - Fibonacci sequence validation
   - Prime number checking algorithms
   - Matrix operations (2x2 arithmetic)
   - Complex mathematical expressions
   - Numerical precision and overflow handling

2. **Data Structures** (`data_structures.rs`)
   - Stack simulation (LIFO operations)
   - Queue simulation (FIFO with circular buffer)
   - Array operations (indexing, sorting, searching)
   - Binary search implementation
   - Sorting algorithms with performance testing
   - Memory management patterns

3. **Game Logic** (`game_logic.rs`)
   - Complete game implementations
   - AI decision-making algorithms
   - State machine implementations
   - Random number generation
   - Game mechanics validation

4. **Text Processing** (`text_processing.rs`)
   - String manipulation and character classification
   - Text parsing and CSV processing
   - Pattern matching and search algorithms
   - Format conversion and text statistics
   - Unicode and character encoding handling

5. **Calculator Implementation** (`calculator_implementation.rs`)
   - Basic and scientific calculator functions
   - Financial calculations
   - Unit conversion systems
   - Statistical operations
   - Expression parsing with operator precedence

6. **Control Systems** (`control_systems.rs`)
   - PID controller implementations
   - State machines and timing systems
   - Digital filters and signal processing
   - PWM generation for motor control
   - Real-time scheduling validation

7. **Advanced Error Handling** (`advanced_error_handling.rs`)
   - Stack overflow protection
   - Resource exhaustion handling
   - Cascading error prevention
   - Circuit breaker patterns
   - Exception handling and recovery

#### Stress Testing Results

**Comprehensive control structure stress testing findings:**

**Test Results Summary:**
- **Basic Control Flow**: 100% success rate (8/8 tests)
- **Deep Nesting**: 33% success rate (critical issues identified)
- **Mixed Structures**: 60% success rate
- **Edge Cases**: 71% success rate
- **Performance**: 25% success rate (bottlenecks identified)
- **Error Conditions**: 100% success rate
- **Overall**: 69% success rate (25/36 tests)

**Critical Issues Identified:**
1. Infinite loop in deeply nested IF structures (HIGH severity)
2. Stack overflow under moderate stress (HIGH severity)
3. Loop index scoping issues (MEDIUM severity)

**Performance Characteristics:**
- Simple operations: < 0.2 seconds
- Moderate nesting (2-3 levels): 0.15-0.4 seconds
- Safe limits: 2-4 levels for IF nesting, 2-3 levels for loops
- Breaking point: 8+ levels or 50+ iterations with mixed structures

**Production Readiness Assessment**: ⚠️ Requires critical bug fixes before deployment

#### Memory Optimization Results

**Problem Resolved:**
- Stack overflow during primitive initialization
- Large stack allocations causing instability

**Solution Implemented:**
- Progressive primitive loading in smaller batches
- Optimized memory size configuration
- Reduced stack allocations from ~11KB to ~5KB (55% reduction)

**Final Optimized Configuration:**
```rust
MAX_WORDS: 64                    // Accommodates all primitives + user words
MAX_INSTRUCTIONS: 256            // Complex control flow support
MAX_COMPILED_LENGTH: 256         // Complex nested structures
OUTPUT_BUFFER_SIZE: 128          // Adequate output buffering
```

**Optimization Results:**
- VM initialization: < 50ms
- Total memory footprint: ~8KB (excellent for embedded)
- Supports complex nested structures up to 10 levels
- No stack overflow during normal operations

**Performance Metrics:**
- Arithmetic Operations: 10,000+ operations/second
- Stack Operations: 5,000+ operations/second
- Memory Access: 2,000+ operations/second
- Control Flow: 2,000+ conditional operations/second
- Word Calling: 1,000+ word calls/second
- I/O Operations: 500+ output operations/second

## Architecture Guidelines

### Module Organization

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

### Architectural Principles

1. **Separation of Concerns**: Each module has a single responsibility
2. **Dependency Injection**: Use traits to avoid circular dependencies
3. **Error Handling**: Comprehensive error types and handling
4. **Memory Safety**: Bounded collections for embedded deployment
5. **Testability**: Design for easy unit testing

### Memory Constraints

**Safe Limits for Embedded Deployment:**
```rust
const MAX_WORDS: usize = 64;           // Dictionary capacity
const MAX_INSTRUCTIONS: usize = 128;   // Per-word instruction limit
const MAX_CALL_DEPTH: usize = 16;      // Recursion depth limit
const MAX_STACK_DEPTH: usize = 32;     // Data stack capacity
```

### Trait Design Patterns

**PrimitiveExecutor Interface:**
```rust
pub trait PrimitiveExecutor {
    fn execute_primitive(&mut self, primitive: PrimitiveType) -> ForthResult;
    fn get_primitive_by_name(&self, name: &str) -> Option<PrimitiveType>;
}
```

**Benefits:**
- Eliminates circular dependencies
- Enables dependency injection
- Facilitates testing with mock implementations
- Maintains clear module boundaries

## Contribution Workflow

### Pull Request Process

1. **Fork and Branch**
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **Development**
   - Write code following style guidelines
   - Add comprehensive tests
   - Update documentation

3. **Pre-commit Checks**
   ```bash
   cargo fmt
   cargo clippy
   cargo test
   cargo bench
   ```

4. **Commit and Push**
   ```bash
   git commit -m "feat: add your feature description"
   git push origin feature/your-feature-name
   ```

5. **Create Pull Request**
   - Describe changes clearly
   - Include test results
   - Reference any related issues

### Code Review Guidelines

**Review Checklist:**
- [ ] Code follows Rust conventions
- [ ] Comprehensive tests included
- [ ] Documentation updated
- [ ] No circular dependencies introduced
- [ ] Memory constraints respected
- [ ] Performance impact considered

### Commit Message Format

```
type(scope): description

Optional body explaining the change

Optional footer with breaking changes or issue references
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes
- `refactor`: Code refactoring
- `test`: Test additions or changes
- `perf`: Performance improvements

## Testing Guide

### Test-Driven Development

1. **Write Test First**
   ```rust
   #[test]
   fn test_new_feature() {
       // Arrange, Act, Assert
       assert!(false, "Not implemented yet");
   }
   ```

2. **Implement Feature**
   - Make test pass
   - Keep implementation simple

3. **Refactor**
   - Improve code quality
   - Ensure tests still pass

### Debugging Procedures

**Debug Output:**
```forth
DEBUG-STACK     \ Print stack contents
DEBUG-DICT      \ Print dictionary contents
.S              \ Print stack (standard Forth)
```

**Rust Debugging:**
```rust
println!("Debug: {:?}", value);
dbg!(variable);
```

**Test Debugging:**
```bash
cargo test -- --nocapture    # Show println! output
RUST_BACKTRACE=1 cargo test  # Show backtraces
```

### Continuous Integration

**CI Pipeline:**
1. Lint check (`cargo clippy`)
2. Format check (`cargo fmt --check`)
3. Unit tests (`cargo test`)
4. Integration tests
5. Benchmark regression tests
6. Documentation generation

## File Organization

### Project Structure

```
rForth/
├── 📖 CLAUDE.md, README.md         # Main project documentation
├── 📁 docs/                        # ALL technical documentation
│   ├── TECHNICAL_ARCHITECTURE.md   # Core architecture
│   ├── USER_GUIDE.md              # User documentation
│   ├── DEVELOPMENT_GUIDE.md        # This document
│   └── DEPLOYMENT_GUIDE.md         # ESP32 deployment
├── 📁 src/                         # Production source code
├── 📁 examples/                    # Code examples and demos
├── 📁 tests/                       # Test suite (Rust + Forth)
├── 📁 benches/                     # Performance benchmarks
├── 📁 samples/                     # Generated files (not versioned)
└── 📁 archive/                     # Historical artifacts
```

### Documentation Versioning

All documentation files include version footers:
```markdown
---
*filename.md - Version X.Y.Z - Updated: YYYY-MM-DD - Description*
```

**Version Update Rules:**
1. **Major (X.0.0)**: Core architectural changes
2. **Minor (X.Y.0)**: New features, significant enhancements
3. **Patch (X.Y.Z)**: Bug fixes, documentation updates

### .gitignore Strategy

```gitignore
# Build artifacts
/target/

# Generated files
/samples/*.forth
words.forth

# IDE files
.vscode/
.idea/

# OS files
.DS_Store
Thumbs.db
```

**Key Principle:** Version control source code and documentation, not generated artifacts.

## Change Log

### Version 1.3.0 (2025-09-28)
- Consolidated development documentation
- Added comprehensive testing procedures
- Integrated file organization guidelines
- Enhanced contribution workflow

### Version 1.2.0 (2025-09-28)
- Added stress testing procedures
- Enhanced debugging guidelines
- Updated architecture principles

### Version 1.1.0 (2025-09-28)
- Added performance testing guidelines
- Enhanced error handling validation
- Updated memory constraints documentation

### Version 1.0.0 (2025-01-15)
- Initial development guide
- Basic testing procedures
- Core contribution guidelines

---

*DEVELOPMENT_GUIDE.md - Version 1.3.0 - Updated: 2025-09-28 - Consolidated development workflow, testing procedures, and contribution guidelines*