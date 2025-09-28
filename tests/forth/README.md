# rForth Test Suite

This directory contains comprehensive test files for the rForth implementation, organized by functional area.

## Test Files

### Core Functionality Tests
- `test_io_output_comprehensive.forth` - I/O operations, printing, character output
- `test_stack_operations_comprehensive.forth` - Stack manipulation (DUP, SWAP, ROT, etc.)
- `test_arithmetic_comprehensive.forth` - Mathematical operations (+, -, *, /, MOD, etc.)
- `test_comparison_logical_comprehensive.forth` - Comparisons and bitwise operations

### Control Flow Tests  
- `test_if_then_else_comprehensive.forth` - Conditional execution, nested IF statements
- `test_do_loop_comprehensive.forth` - Loop constructs (DO/LOOP, ?DO, +LOOP, I, J, LEAVE)

### Advanced Tests
- `test_edge_cases_stress.forth` - Boundary conditions, error cases, stress testing

### Test Runner
- `run_all_tests.forth` - Master test documentation and quick smoke test

## Running Tests

Execute individual test files:
```bash
cargo run --release -- tests/forth/test_io_output_comprehensive.forth
cargo run --release -- tests/forth/test_stack_operations_comprehensive.forth
cargo run --release -- tests/forth/test_arithmetic_comprehensive.forth
cargo run --release -- tests/forth/test_comparison_logical_comprehensive.forth
cargo run --release -- tests/forth/test_if_then_else_comprehensive.forth
cargo run --release -- tests/forth/test_do_loop_comprehensive.forth
cargo run --release -- tests/forth/test_edge_cases_stress.forth
```

## Test Coverage

### Implemented Features ✅
- **Stack Operations**: DUP, DROP, SWAP, ROT, OVER, DEPTH, CLEAR
- **Arithmetic**: +, -, *, /, MOD, NEGATE, ABS, MIN, MAX
- **Comparisons**: =, <>, <, >, <=, >=, 0=, 0<>, 0<, 0>
- **Bitwise**: AND, OR, XOR, INVERT, LSHIFT, RSHIFT
- **I/O**: ., EMIT, CR, SPACE, SPACES
- **Control Flow**: IF/THEN/ELSE (with nesting)
- **Loops**: DO/LOOP, ?DO, +LOOP, I, J, LEAVE, UNLOOP
- **System**: WORDS, BYE

### Pending Features ⏳
- **Word Definitions**: : (colon) and ; (semicolon)
- **Variables**: VARIABLE, CONSTANT
- **String Literals**: ." (dot-quote) with proper parsing
- **Advanced Loops**: BEGIN/UNTIL, BEGIN/WHILE/REPEAT
- **Memory Operations**: @, !, C@, C!
- **Compilation Modes**: Proper compile vs interpret states

## Expected Behavior

Each test file contains expected output in comments. Tests are designed to:
1. Verify correct functionality
2. Test edge cases and boundary conditions
3. Ensure proper error handling
4. Validate nested and complex operations
5. Stress test the implementation

## Test Results Validation

Tests should be examined for:
- Correct numerical output
- Proper stack behavior (depth management)
- Expected control flow execution
- Error handling for invalid operations
- Memory and performance characteristics