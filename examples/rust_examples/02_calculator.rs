//! Calculator example demonstrating Forth as a postfix calculator
//!
//! # HOW TO RUN THIS EXAMPLE:
//! ```bash
//! # From the project root directory:
//! cargo run --example calculator
//!
//! # Or compile and run separately:
//! cargo build --example calculator
//! ./target/debug/examples/calculator
//! ```
//!
//! # WHAT THIS EXAMPLE DEMONSTRATES:
//! - Converting infix notation to postfix (Reverse Polish Notation)
//! - Basic calculator operations (+, -, *, /, MOD)
//! - Advanced mathematical functions (ABS, MIN, MAX)
//! - Bitwise operations (AND, OR, XOR, LSHIFT, RSHIFT)
//! - Real-world calculation examples (temperature conversion, quadratic equations)
//! - Stack-based calculation advantages
//!
//! # LEARNING OBJECTIVES:
//! - Master postfix notation for mathematical expressions
//! - Understand how Forth eliminates the need for parentheses
//! - Learn to think in terms of stack-based operations
//! - See practical applications of Forth as a calculator
//!
//! # PRACTICAL USE CASES:
//! - Scientific calculations
//! - Engineering computations
//! - Financial calculations
//! - Embedded system math operations

use rforth::core::vm::ForthVM;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut vm = ForthVM::new();
    
    println!("=== Forth Postfix Calculator ===\n");
    println!("Demonstrating various calculations using Forth syntax\n");
    
    // Basic arithmetic examples
    let calculations = vec![
        ("2 + 3", "2 3 +"),
        ("10 - 4", "10 4 -"),
        ("6 * 7", "6 7 *"),
        ("20 / 4", "20 4 /"),
        ("17 % 5", "17 5 MOD"),
        ("(5 + 3) * 2", "5 3 + 2 *"),
        ("10 + 2 * 3", "10 2 3 * +"),
        ("(10 + 2) * 3", "10 2 + 3 *"),
        ("20 / (2 + 3)", "20 2 3 + /"),
        ("sqrt(16) ≈ 4²", "4 DUP *"),  // 4 squared as approximation
    ];
    
    for (infix, postfix) in calculations {
        println!("Infix:   {}", infix);
        println!("Postfix: {}", postfix);
        
        match vm.execute_line(postfix) {
            Ok(_) => {
                vm.execute_line(".")?;
                print!("Result:  {}", vm.get_output());
                vm.clear_output();
            }
            Err(e) => {
                println!("Error:   {:?}", e);
            }
        }
        
        println!("Stack:   {:?}", vm.stack_contents());
        vm.execute_line("CLEAR")?;
        println!();
    }
    
    // Advanced calculator features
    println!("=== Advanced Features ===\n");
    
    // Absolute value
    println!("Absolute value of -42:");
    vm.execute_line("-42 ABS .")?;
    print!("Result: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Min/Max
    println!("Min and Max:");
    vm.execute_line("15 23 MIN .")?;
    print!("MIN(15, 23) = {}", vm.get_output());
    vm.clear_output();
    
    vm.execute_line("15 23 MAX .")?;
    print!("MAX(15, 23) = {}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Bitwise operations
    println!("Bitwise operations:");
    vm.execute_line("0xFF 0xAA AND .")?;
    print!("0xFF AND 0xAA = {} (decimal)\n", vm.get_output());
    vm.clear_output();
    
    vm.execute_line("0x0F 0xF0 OR .")?;
    print!("0x0F OR 0xF0 = {} (decimal)\n", vm.get_output());
    vm.clear_output();
    
    vm.execute_line("0xFF 0xAA XOR .")?;
    print!("0xFF XOR 0xAA = {} (decimal)\n", vm.get_output());
    vm.clear_output();
    println!();
    
    // Shift operations
    println!("Shift operations:");
    vm.execute_line("5 2 LSHIFT .")?;
    print!("5 << 2 = {} (5 * 4)\n", vm.get_output());
    vm.clear_output();
    
    vm.execute_line("20 2 RSHIFT .")?;
    print!("20 >> 2 = {} (20 / 4)\n", vm.get_output());
    vm.clear_output();
    println!();
    
    // Complex calculation: Convert Celsius to Fahrenheit
    // Formula: F = C * 9 / 5 + 32
    println!("Temperature conversion (25°C to Fahrenheit):");
    println!("Formula: F = C * 9 / 5 + 32");
    println!("Forth: 25 9 * 5 / 32 +");
    
    vm.execute_line("25 9 * 5 / 32 + .")?;
    print!("25°C = {}°F\n", vm.get_output());
    vm.clear_output();
    println!();
    
    // Quadratic calculation: ax² + bx + c
    // Example: 2x² + 3x + 1 where x = 4
    println!("Quadratic equation: 2x² + 3x + 1 where x = 4");
    println!("Forth: 4 DUP DUP * 2 * SWAP 3 * + 1 +");
    
    vm.execute_line("4 DUP DUP * 2 * SWAP 3 * + 1 + .")?;
    print!("Result: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Demonstrate stack-based advantages
    println!("=== Stack-based Calculation Advantages ===\n");
    println!("Calculate: ((a + b) * c) - ((d - e) / f)");
    println!("Where a=10, b=5, c=3, d=20, e=8, f=4");
    println!();
    
    println!("Traditional approach would need temporary variables.");
    println!("Forth approach uses the stack naturally:");
    println!("10 5 + 3 *    \\ First part: (10+5)*3 = 45");
    println!("20 8 - 4 /    \\ Second part: (20-8)/4 = 3");  
    println!("-             \\ Subtract: 45-3 = 42");
    
    vm.execute_line("10 5 + 3 * 20 8 - 4 / - .")?;
    print!("Final result: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    println!("=== Calculator Demo Complete ===");
    
    Ok(())
}