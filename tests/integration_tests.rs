//! Integration tests for rForth
//!
//! These tests verify the complete system behavior including VM, parser,
//! dictionary, and primitive operations working together.

use rforth::core::vm::ForthVM;
use rforth::ForthError;

#[test]
fn test_basic_arithmetic() {
    let mut vm = ForthVM::new_minimal();
    
    // Test basic addition
    vm.execute_line("5 3 +").unwrap();
    assert_eq!(vm.stack_contents(), &[8]);
    
    // Test subtraction
    vm.execute_line("10 4 -").unwrap();
    assert_eq!(vm.stack_contents(), &[8, 6]);
    
    // Test multiplication
    vm.execute_line("*").unwrap();
    assert_eq!(vm.stack_contents(), &[48]);
}

#[test]
fn test_stack_operations() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("1 2 3").unwrap();
    assert_eq!(vm.stack_contents(), &[1, 2, 3]);
    
    vm.execute_line("DUP").unwrap();
    assert_eq!(vm.stack_contents(), &[1, 2, 3, 3]);
    
    vm.execute_line("SWAP").unwrap();
    assert_eq!(vm.stack_contents(), &[1, 2, 3, 3]);
    
    vm.execute_line("DROP").unwrap();
    assert_eq!(vm.stack_contents(), &[1, 2, 3]);
    
    vm.execute_line("ROT").unwrap();
    assert_eq!(vm.stack_contents(), &[2, 3, 1]);
}

#[test]
fn test_comparison_operations() {
    let mut vm = ForthVM::new_minimal();
    
    // Test equality
    vm.execute_line("5 5 =").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
    
    vm.execute_line("DROP 3 7 =").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // false
    
    // Test less than
    vm.execute_line("DROP 3 7 <").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
    
    // Test greater than
    vm.execute_line("DROP 10 5 >").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
}

#[test]
fn test_logical_operations() {
    let mut vm = ForthVM::new_minimal();
    
    // Test bitwise AND
    vm.execute_line("0xFF 0xF0 AND").unwrap();
    assert_eq!(vm.stack_contents(), &[0xF0]);
    
    // Test bitwise OR
    vm.execute_line("DROP 0x0F 0xF0 OR").unwrap();
    assert_eq!(vm.stack_contents(), &[0xFF]);
    
    // Test XOR
    vm.execute_line("DROP 0xFF 0xAA XOR").unwrap();
    assert_eq!(vm.stack_contents(), &[0x55]);
}

#[test]
fn test_number_formats() {
    let mut vm = ForthVM::new_minimal();
    
    // Decimal
    vm.execute_line("42").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
    
    // Hexadecimal
    vm.execute_line("0xFF").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 255]);
    
    // Binary
    vm.execute_line("0b1010").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 255, 10]);
}

#[test]
fn test_comments() {
    let mut vm = ForthVM::new_minimal();
    
    // Line comment
    vm.execute_line("42 \\ this is a comment").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
    
    // Block comment
    vm.execute_line("84 ( this is also a comment ) 100").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 84, 100]);
}

#[test]
fn test_complex_expressions() {
    let mut vm = ForthVM::new_minimal();
    
    // Test: (10 + 5) * 2 - 3 = 27
    vm.execute_line("10 5 + 2 * 3 -").unwrap();
    assert_eq!(vm.stack_contents(), &[27]);
}

#[test]
fn test_depth_and_clear() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("1 2 3 4 5").unwrap();
    vm.execute_line("DEPTH").unwrap();
    assert_eq!(vm.stack_contents(), &[1, 2, 3, 4, 5, 5]);
    
    vm.execute_line("CLEAR").unwrap();
    assert_eq!(vm.stack_contents(), &[]);
    
    vm.execute_line("DEPTH").unwrap();
    assert_eq!(vm.stack_contents(), &[0]);
}

#[test]
fn test_min_max() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("10 20 MIN").unwrap();
    assert_eq!(vm.stack_contents(), &[10]);
    
    vm.execute_line("30 MAX").unwrap();
    assert_eq!(vm.stack_contents(), &[30]);
}

#[test]
fn test_negate_abs() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("42 NEGATE").unwrap();
    assert_eq!(vm.stack_contents(), &[-42]);
    
    vm.execute_line("ABS").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
    
    vm.execute_line("-15 ABS").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 15]);
}

#[test]
fn test_shift_operations() {
    let mut vm = ForthVM::new_minimal();
    
    // Left shift: 5 << 2 = 20
    vm.execute_line("5 2 LSHIFT").unwrap();
    assert_eq!(vm.stack_contents(), &[20]);
    
    // Right shift: 20 >> 2 = 5
    vm.execute_line("2 RSHIFT").unwrap();
    assert_eq!(vm.stack_contents(), &[5]);
}

#[test]
fn test_zero_comparisons() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("0 0=").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
    
    vm.execute_line("DROP 5 0=").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // false
    
    vm.execute_line("DROP -5 0<").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
    
    vm.execute_line("DROP 5 0>").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
}

#[test]
fn test_error_handling() {
    let mut vm = ForthVM::new_minimal();
    
    // Stack underflow
    let result = vm.execute_line("+");
    assert!(matches!(result, Err(ForthError::StackUnderflow)));
    
    // Division by zero
    vm.execute_line("5 0").unwrap();
    let result = vm.execute_line("/");
    assert!(matches!(result, Err(ForthError::DivisionByZero)));
    
    // Unknown word
    let result = vm.execute_line("UNKNOWN_WORD");
    assert!(matches!(result, Err(ForthError::UnknownWord(_))));
}

#[test]
fn test_program_execution() {
    let mut vm = ForthVM::new_minimal();
    
    let program = r#"
        \ Test program
        5 3 +        ( Result: 8 )
        DUP          ( Result: 8 8 )
        2 *          ( Result: 8 16 )
        SWAP         ( Result: 16 8 )
        -            ( Result: 8 )
    "#;
    
    vm.execute_program(program).unwrap();
    assert_eq!(vm.stack_contents(), &[8]);
}

#[test]
fn test_vm_reset() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("1 2 3 4 5").unwrap();
    assert_eq!(vm.stack_contents().len(), 5);
    
    vm.reset();
    assert_eq!(vm.stack_contents().len(), 0);
    assert!(vm.is_running());
}

#[test]
fn test_system_info() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("1 2 3").unwrap();
    
    let info = vm.system_info();
    assert_eq!(info.stack_depth, 3);
    assert_eq!(info.return_stack_depth, 0);
    assert!(info.dictionary_size > 0);
    assert!(info.running);
}

#[test]
fn test_output_operations() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("42 .").unwrap();
    let output = vm.get_output();
    assert!(output.contains("42"));
    
    vm.clear_output();
    assert_eq!(vm.get_output(), "");
}

#[test]
fn test_multiline_input() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("10").unwrap();
    vm.execute_line("20").unwrap();
    vm.execute_line("+").unwrap();
    vm.execute_line("5").unwrap();
    vm.execute_line("*").unwrap();
    
    assert_eq!(vm.stack_contents(), &[150]);
}

#[test]
fn test_over_operation() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("1 2 OVER").unwrap();
    assert_eq!(vm.stack_contents(), &[1, 2, 1]);
}

#[test]
fn test_modulo_operation() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("17 5 MOD").unwrap();
    assert_eq!(vm.stack_contents(), &[2]);
    
    vm.execute_line("DROP -17 5 MOD").unwrap();
    assert_eq!(vm.stack_contents(), &[-2]);
}

#[test]
fn test_invert_operation() {
    let mut vm = ForthVM::new_minimal();
    
    vm.execute_line("0 INVERT").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // All bits set
    
    vm.execute_line("INVERT").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // All bits clear
}
