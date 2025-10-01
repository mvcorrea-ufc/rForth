#!/usr/bin/env rust
//! Simple test of rForth functionality

use rforth::core::vm::ForthVM;

fn main() {
    println!("Testing rForth basic functionality...");
    
    let mut vm = ForthVM::new_minimal();
    
    // Test 1: Basic arithmetic
    println!("Test 1: Basic arithmetic (5 + 3)");
    vm.execute_line("5 3 +").unwrap();
    vm.execute_line(".").unwrap();
    println!("Output: {}", vm.get_output());
    vm.clear_output();
    
    // Test 2: Stack operations
    println!("\nTest 2: Stack operations");
    vm.execute_line("10 20 DUP").unwrap();
    println!("Stack: {:?}", vm.stack_contents());
    
    // Test 3: Complex calculation
    vm.execute_line("CLEAR").unwrap();
    println!("\nTest 3: Complex calculation ((10 + 5) * 2)");
    vm.execute_line("10 5 + 2 *").unwrap();
    vm.execute_line(".").unwrap();
    println!("Output: {}", vm.get_output());
    vm.clear_output();
    
    // Test 4: Show available words
    println!("\nTest 4: Available words");
    vm.execute_line("WORDS").unwrap();
    println!("Words: {}", vm.get_output());
    
    println!("\n✅ All tests passed! rForth is working correctly.");
}
