\ Master test runner - loads and executes all comprehensive test suites
\ This file demonstrates which tests should be run manually

\ NOTE: This is a documentation file showing test execution order
\ Run each test file individually with: cargo run --release -- tests/forth/[filename]

\ Test execution order:
\ 1. Basic I/O and Output
\    cargo run --release -- tests/forth/test_io_output_comprehensive.forth

\ 2. Stack Operations  
\    cargo run --release -- tests/forth/test_stack_operations_comprehensive.forth

\ 3. Arithmetic Operations
\    cargo run --release -- tests/forth/test_arithmetic_comprehensive.forth

\ 4. Comparison and Logical Operations
\    cargo run --release -- tests/forth/test_comparison_logical_comprehensive.forth

\ 5. Conditional Control Flow
\    cargo run --release -- tests/forth/test_if_then_else_comprehensive.forth

\ 6. Loop Control Flow
\    cargo run --release -- tests/forth/test_do_loop_comprehensive.forth

\ 7. Edge Cases and Stress Tests
\    cargo run --release -- tests/forth/test_edge_cases_stress.forth

\ Quick smoke test - basic functionality
42 . CR
3 0 DO I . LOOP CR
1 IF 100 ELSE 200 THEN . CR
DEPTH . CR