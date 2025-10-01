//! Advanced word definition examples demonstrating recursive and complex definitions
//!
//! # HOW TO RUN THIS EXAMPLE:
//! ```bash
//! # From the project root directory:
//! cargo run --example word_definitions
//!
//! # Or compile and run separately:
//! cargo build --example word_definitions
//! ./target/debug/examples/word_definitions
//! ```
//!
//! # WHAT THIS EXAMPLE DEMONSTRATES:
//! - Recursive word definitions (factorial, Fibonacci)
//! - Words calling other user-defined words
//! - Complex mathematical algorithms
//! - File I/O operations (SAVE-WORDS, LOAD-WORDS)
//! - Practical word composition patterns
//!
//! # LEARNING OBJECTIVES:
//! - Master recursive programming in Forth
//! - Learn to compose complex functionality from simple words
//! - Understand word definition lifecycle and persistence
//! - Practice modular programming techniques
//!
//! # PRACTICAL USE CASES:
//! - Mathematical function libraries
//! - Domain-specific language creation
//! - Reusable algorithm implementations
//! - Modular system development

use rforth::core::vm::ForthVM;
use rforth::ForthResult;

fn main() -> ForthResult {
    let mut vm = ForthVM::new();
    
    println!("=== Advanced Word Definitions ===\n");
    
    // Example 1: Basic word composition
    println!("1. Basic Word Composition:");
    println!("   Building complex operations from simple words");
    
    let basic_words = r#"
        : DOUBLE 2 * ;
        : TRIPLE 3 * ;
        : QUADRUPLE DOUBLE DOUBLE ;
        : DOZEN 12 * ;
        : SQUARE DUP * ;
        : CUBE DUP SQUARE * ;
    "#;
    
    vm.execute_program(basic_words)?;
    
    println!("   Testing composed words:");
    let tests = vec![
        ("5 DOUBLE", "5 * 2 = 10"),
        ("4 TRIPLE", "4 * 3 = 12"),
        ("3 QUADRUPLE", "3 * 4 = 12"),
        ("2 DOZEN", "2 * 12 = 24"),
        ("5 SQUARE", "5² = 25"),
        ("3 CUBE", "3³ = 27"),
    ];
    
    for (code, description) in tests {
        println!("   {}: ", description);
        vm.execute_line(code)?;
        vm.execute_line(".")?;
        print!("   Result: {}", vm.get_output());
        vm.clear_output();
        println!();
    }
    println!();
    
    // Example 2: Recursive factorial
    println!("2. Recursive Factorial Definition:");
    println!("   Mathematical recursion in Forth");
    
    let factorial_def = r#"
        : FACTORIAL ( n -- n! )
          DUP 1 <= IF 
            DROP 1 
          ELSE 
            DUP 1 - FACTORIAL * 
          THEN ;
    "#;
    
    vm.execute_program(factorial_def)?;
    
    println!("   Testing factorial:");
    for n in 0..=7 {
        vm.execute_line(&format!("{} FACTORIAL", n))?;
        vm.execute_line(".")?;
        print!("   {}! = {}", n, vm.get_output());
        vm.clear_output();
        println!();
    }
    println!();
    
    // Example 3: Recursive Fibonacci
    println!("3. Recursive Fibonacci Sequence:");
    println!("   Classic recursive algorithm");
    
    let fibonacci_def = r#"
        : FIBONACCI ( n -- fib-n )
          DUP 2 < IF 
            \ Base cases: fib(0) = 0, fib(1) = 1
          ELSE 
            DUP 1 - FIBONACCI 
            SWAP 2 - FIBONACCI + 
          THEN ;
    "#;
    
    vm.execute_program(fibonacci_def)?;
    
    println!("   Testing Fibonacci sequence:");
    for n in 0..=10 {
        vm.execute_line(&format!("{} FIBONACCI", n))?;
        vm.execute_line(".")?;
        print!("   fib({}) = {}", n, vm.get_output());
        vm.clear_output();
        println!();
    }
    println!();
    
    // Example 4: Mathematical utilities
    println!("4. Mathematical Utility Library:");
    println!("   Collection of useful mathematical functions");
    
    let math_library = r#"
        : GCD ( a b -- gcd )
          BEGIN 
            DUP 0<> 
          WHILE 
            DUP ROT SWAP MOD 
          REPEAT 
          DROP ;
        
        : LCM ( a b -- lcm )
          2DUP GCD 
          ROT ROT * SWAP / ;
        
        : POWER ( base exp -- result )
          DUP 0= IF 
            2DROP 1 
          ELSE 
            1 SWAP 0 DO 
              OVER * 
            LOOP 
            SWAP DROP 
          THEN ;
        
        : IS-EVEN ( n -- flag )
          2 MOD 0= ;
        
        : IS-ODD ( n -- flag )
          IS-EVEN 0= ;
    "#;
    
    vm.execute_program(math_library)?;
    
    println!("   Testing mathematical utilities:");
    let math_tests = vec![
        ("12 18 GCD", "GCD(12, 18)"),
        ("4 6 LCM", "LCM(4, 6)"),
        ("2 8 POWER", "2^8"),
        ("15 IS-EVEN", "15 is even?"),
        ("16 IS-EVEN", "16 is even?"),
        ("7 IS-ODD", "7 is odd?"),
    ];
    
    for (code, description) in math_tests {
        println!("   {}: ", description);
        vm.execute_line(code)?;
        vm.execute_line(".")?;
        print!("   Result: {}", vm.get_output());
        vm.clear_output();
        println!();
    }
    println!();
    
    // Example 5: String and character utilities
    println!("5. Character Processing Utilities:");
    println!("   Text processing functions");
    
    let char_utilities = r#"
        : IS-DIGIT ( c -- flag )
          DUP 48 >= SWAP 57 <= AND ;
        
        : IS-UPPER ( c -- flag )
          DUP 65 >= SWAP 90 <= AND ;
        
        : IS-LOWER ( c -- flag )
          DUP 97 >= SWAP 122 <= AND ;
        
        : TO-UPPER ( c -- c' )
          DUP IS-LOWER IF 
            32 - 
          THEN ;
        
        : TO-LOWER ( c -- c' )
          DUP IS-UPPER IF 
            32 + 
          THEN ;
    "#;
    
    vm.execute_program(char_utilities)?;
    
    println!("   Testing character utilities:");
    let char_tests = vec![
        ("65", "A", "IS-UPPER"),  // ASCII 'A'
        ("97", "a", "IS-LOWER"),  // ASCII 'a'  
        ("51", "3", "IS-DIGIT"),  // ASCII '3'
        ("97", "a", "TO-UPPER"),  // Convert 'a' to 'A'
        ("65", "A", "TO-LOWER"),  // Convert 'A' to 'a'
    ];
    
    for (ascii, char, func) in char_tests {
        println!("   {} ('{}') {}: ", ascii, char, func);
        vm.execute_line(&format!("{} {}", ascii, func))?;
        if func.contains("TO-") {
            vm.execute_line("DUP . EMIT")?;
        } else {
            vm.execute_line(".")?;
        }
        print!("   Result: {}", vm.get_output());
        vm.clear_output();
        println!();
    }
    println!();
    
    // Example 6: Data structure utilities
    println!("6. Array and Data Structure Utilities:");
    println!("   Working with arrays and collections");
    
    let array_utilities = r#"
        : ARRAY-SUM ( n0 n1 ... nk k -- sum )
          0 SWAP 0 DO + LOOP ;
        
        : ARRAY-MIN ( n0 n1 ... nk k -- min )
          DUP 1 <= IF 
            DROP 
          ELSE 
            1 - 0 DO MIN LOOP 
          THEN ;
        
        : ARRAY-MAX ( n0 n1 ... nk k -- max )
          DUP 1 <= IF 
            DROP 
          ELSE 
            1 - 0 DO MAX LOOP 
          THEN ;
        
        : ARRAY-AVERAGE ( n0 n1 ... nk k -- avg )
          DUP >R ARRAY-SUM R> / ;
    "#;
    
    vm.execute_program(array_utilities)?;
    
    println!("   Testing array utilities:");
    println!("   Array: [1, 3, 5, 7, 9]");
    
    vm.execute_line("1 3 5 7 9 5 ARRAY-SUM")?;
    vm.execute_line(".")?;
    print!("   Sum: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    vm.execute_line("1 3 5 7 9 5 ARRAY-MIN")?;
    vm.execute_line(".")?;
    print!("   Min: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    vm.execute_line("1 3 5 7 9 5 ARRAY-MAX")?;
    vm.execute_line(".")?;
    print!("   Max: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    vm.execute_line("1 3 5 7 9 5 ARRAY-AVERAGE")?;
    vm.execute_line(".")?;
    print!("   Average: {}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 7: File I/O demonstration
    println!("7. Word Persistence - Save and Load:");
    println!("   Demonstrating word definition persistence");
    
    println!("   Saving all defined words to file...");
    vm.execute_line("SAVE-WORDS")?;
    print!("   {}", vm.get_output());
    vm.clear_output();
    
    println!("   Exporting words with enhanced formatting...");
    vm.execute_line("EXPORT-WORDS")?;
    print!("   {}", vm.get_output());
    vm.clear_output();
    println!();
    
    println!("=== Advanced Word Definitions Complete ===");
    println!("Check 'words.forth' and 'exported_words.forth' for saved definitions!");
    
    Ok(())
}