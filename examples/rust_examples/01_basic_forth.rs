//! Basic Forth examples demonstrating core functionality
//!
//! # HOW TO RUN THIS EXAMPLE:
//! ```bash
//! # From the project root directory:
//! cargo run --example basic_forth
//!
//! # Or compile and run separately:
//! cargo build --example basic_forth
//! ./target/debug/examples/basic_forth
//! ```
//!
//! # WHAT THIS EXAMPLE DEMONSTRATES:
//! - Basic arithmetic operations (+, -, *, /)
//! - Stack manipulation (DUP, SWAP, ROT, CLEAR)
//! - Logical operations (AND, OR, XOR)
//! - Comparison operations (>, =, <)
//! - Advanced stack operations (DEPTH, OVER)
//! - Complex multi-step calculations
//!
//! # LEARNING OBJECTIVES:
//! - Understand postfix notation (Reverse Polish Notation)
//! - Learn how the Forth stack works
//! - See how complex expressions decompose into simple operations
//! - Practice reading and writing Forth code

use rforth::core::vm::ForthVM;
use rforth::ForthResult;

fn main() -> ForthResult {
    let mut vm = ForthVM::new();
    
    println!("=== Basic Forth Examples ===\n");
    
    // Example 1: Basic arithmetic
    println!("1. Basic Arithmetic:");
    println!("   Code: 5 3 + .");
    vm.execute_line("5 3 +")?;
    vm.execute_line(".")?;
    print!("   Result: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 2: Stack manipulation
    println!("2. Stack Manipulation:");
    println!("   Code: 10 20 30 DUP SWAP ROT");
    vm.execute_line("10 20 30 DUP SWAP ROT")?;
    println!("   Stack: {:?}", vm.stack_contents());
    vm.execute_line("CLEAR")?;
    println!();
    
    // Example 3: Complex calculation
    println!("3. Complex Calculation - (15 + 5) * 2 - 3:");
    println!("   Code: 15 5 + 2 * 3 - .");
    vm.execute_line("15 5 + 2 * 3 - .")?;
    print!("   Result: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 4: Logical operations
    println!("4. Logical Operations:");
    println!("   Code: 0xFF 0xAA AND . \\ Bitwise AND");
    vm.execute_line("0xFF 0xAA AND .")?;
    print!("   Result: {}", vm.get_output());
    vm.clear_output();
    
    println!("   Code: 0x0F 0xF0 OR . \\ Bitwise OR");
    vm.execute_line("0x0F 0xF0 OR .")?;
    print!("   Result: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 5: Comparisons
    println!("5. Comparisons:");
    println!("   Code: 5 3 > . \\ 5 greater than 3?");
    vm.execute_line("5 3 > .")?;
    print!("   Result: {} (true=-1)", vm.get_output());
    vm.clear_output();
    
    println!("   Code: 10 20 = . \\ 10 equals 20?");
    vm.execute_line("10 20 = .")?;
    print!("   Result: {} (false=0)", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 6: Advanced stack operations
    println!("6. Advanced Stack Operations:");
    println!("   Code: 1 2 3 DEPTH . \\ Show stack depth");
    vm.execute_line("1 2 3 DEPTH .")?;
    print!("   Depth: {}", vm.get_output());
    vm.clear_output();
    
    println!("   Code: 1 2 OVER . . . \\ Copy second item to top");
    vm.execute_line("CLEAR 1 2 OVER . . .")?;
    print!("   Output: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 7: Multiple operations
    println!("7. Multiple Operations in Sequence:");
    let program = r#"
        100 25 /     \ Divide 100 by 25 = 4
        DUP          \ Duplicate result = 4 4  
        *            \ Multiply 4 * 4 = 16
        3 +          \ Add 3 = 19
        .            \ Print result
    "#;
    
    println!("   Program:");
    for line in program.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            println!("   {}", trimmed);
        }
    }
    vm.execute_program(program)?;
    print!("   Result: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    println!("=== Examples Complete ===");
    
    Ok(())
}