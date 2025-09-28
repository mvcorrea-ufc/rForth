//! Tests for control flow structures
//!
//! These tests verify that IF/THEN/ELSE structures work correctly,
//! including nested control structures.

use rforth::core::vm::ForthVM;
use rforth::ForthError;

#[test]
fn test_simple_if_true() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: IF true THEN - should execute the IF branch
    vm.execute_line("1 IF 42 THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
}

#[test]
fn test_simple_if_false() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: IF false THEN - should skip the IF branch
    vm.execute_line("0 IF 42 THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[]); // Stack should be empty
}

#[test]
fn test_if_else_true() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: IF true ELSE - should execute IF branch, skip ELSE branch
    vm.execute_line("1 IF 42 ELSE 99 THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
}

#[test]
fn test_if_else_false() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: IF false ELSE - should skip IF branch, execute ELSE branch
    vm.execute_line("0 IF 42 ELSE 99 THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[99]);
}

#[test]
fn test_nested_if_both_true() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: nested IFs with both conditions true
    vm.execute_line("1 IF 1 IF 42 THEN THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
}

#[test]
fn test_nested_if_outer_false() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: nested IFs with outer condition false
    // Should skip everything including the inner IF
    vm.execute_line("0 IF 1 IF 42 THEN THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[]); // Stack should be empty
}

#[test]
fn test_nested_if_outer_true_inner_false() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: nested IFs with outer true, inner false
    vm.execute_line("1 IF 0 IF 42 THEN 99 THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[99]); // Should execute the 99, skip the 42
}

#[test]
fn test_nested_if_with_else() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: nested IF with ELSE
    vm.execute_line("1 IF 0 IF 42 ELSE 84 THEN THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[84]); // Inner IF false, so ELSE executes
}

#[test]
fn test_complex_nested_structure() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: complex nested structure
    // 1 IF ( 0 IF 10 ELSE 20 THEN ) ( 1 IF 30 THEN ) THEN
    vm.execute_line("1 IF 0 IF 10 ELSE 20 THEN 1 IF 30 THEN THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[20, 30]);
}

#[test]
fn test_if_with_arithmetic() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: IF with arithmetic operations
    vm.execute_line("5 3 > IF 100 ELSE 200 THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[100]); // 5 > 3 is true
    
    vm.execute_line("CLEAR 2 7 > IF 100 ELSE 200 THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[200]); // 2 > 7 is false
}

#[test]
fn test_multiple_statements_in_if() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: multiple statements in IF branch
    vm.execute_line("1 IF 10 20 + 5 * THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[150]); // (10 + 20) * 5 = 150
}

#[test]
fn test_multiple_statements_in_else() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: multiple statements in ELSE branch
    vm.execute_line("0 IF 42 ELSE 6 7 * 2 + THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[44]); // (6 * 7) + 2 = 44
}

#[test]
fn test_if_error_conditions() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: THEN without IF should error
    let result = vm.execute_line("THEN");
    assert!(matches!(result, Err(ForthError::CompileError(_))));
    
    // Test: ELSE without IF should error
    let result = vm.execute_line("ELSE");
    assert!(matches!(result, Err(ForthError::CompileError(_))));
}

#[test]
fn test_unmatched_if() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: IF without THEN - should leave control stack in wrong state
    vm.execute_line("1 IF 42").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
    
    // The control stack should still have an entry
    // This would be caught by a more sophisticated error checking system
}

#[test]
fn test_deeply_nested_ifs() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: deeply nested IF structures
    vm.execute_line("1 IF 1 IF 1 IF 1 IF 42 THEN THEN THEN THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
    
    vm.execute_line("CLEAR 1 IF 0 IF 1 IF 1 IF 42 THEN THEN THEN 99 THEN").unwrap();
    assert_eq!(vm.stack_contents(), &[99]); // Second IF is false, so skip to 99
}

#[test]
fn test_if_preserves_stack() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: IF should preserve stack state properly
    vm.execute_line("100 200").unwrap(); // Put some values on stack
    vm.execute_line("1 IF 300 THEN").unwrap(); // Add one more conditionally
    assert_eq!(vm.stack_contents(), &[100, 200, 300]);
    
    vm.execute_line("0 IF 400 THEN").unwrap(); // This should not add anything
    assert_eq!(vm.stack_contents(), &[100, 200, 300]);
}

#[test]
fn test_if_with_stack_operations() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: IF with stack operations
    vm.execute_line("10 20 DUP 20 = IF + ELSE - THEN").unwrap();
    // DUP makes [10, 20, 20], 20 = 20 is true, so we add: 10 + (20 + 20) = 50
    // Wait, that's not right. Let me think about this...
    // Stack after DUP: [10, 20, 20]  
    // Stack after 20: [10, 20, 20, 20]
    // Stack after =: [10, 20, -1] (true)
    // IF executes +: [10, (20 + -1)] = [10, 19]? No...
    
    // Let me fix this test
    vm.reset();
    vm.execute_line("10 20 DUP 20 = IF SWAP + ELSE SWAP - THEN").unwrap();
    // This should be: 10 + 20 = 30 if the comparison is true
    assert_eq!(vm.stack_contents(), &[30]);
}
