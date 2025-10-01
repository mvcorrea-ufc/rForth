//! Advanced control structures example demonstrating complex programming patterns
//!
//! # HOW TO RUN THIS EXAMPLE:
//! ```bash
//! # From the project root directory:
//! cargo run --example control_structures
//!
//! # Or compile and run separately:
//! cargo build --example control_structures
//! ./target/debug/examples/control_structures
//! ```
//!
//! # WHAT THIS EXAMPLE DEMONSTRATES:
//! - Nested IF/THEN/ELSE structures
//! - Complex DO/LOOP patterns with I, J, K, L indices
//! - Conditional loops and early exit with LEAVE
//! - Loop nesting and complex iteration patterns
//! - Decision trees and state machines
//!
//! # LEARNING OBJECTIVES:
//! - Master complex control flow patterns
//! - Understand nested loop index management
//! - Learn to build decision trees in Forth
//! - Practice advanced programming techniques
//!
//! # PRACTICAL USE CASES:
//! - Game logic and AI decision trees
//! - Industrial control algorithms
//! - Data processing pipelines
//! - Mathematical algorithm implementations

use rforth::core::vm::ForthVM;
use rforth::ForthResult;

fn main() -> ForthResult {
    let mut vm = ForthVM::new();
    
    println!("=== Advanced Control Structures ===\n");
    
    // Example 1: Nested IF/THEN/ELSE decision tree
    println!("1. Decision Tree - Number Classification:");
    println!("   Classifying number as: negative, zero, small positive, or large positive");
    
    let decision_tree = r#"
        : CLASSIFY-NUMBER ( n -- )
          DUP 0< IF 
            .\" negative\" 
          ELSE 
            DUP 0= IF 
              .\" zero\" 
            ELSE 
              DUP 10 < IF 
                .\" small positive\" 
              ELSE 
                .\" large positive\" 
              THEN 
            THEN 
          THEN 
          DROP ;
    "#;
    
    vm.execute_program(decision_tree)?;
    
    let test_numbers = vec![-5, 0, 3, 15];
    for num in test_numbers {
        println!("   {} is: ", num);
        vm.execute_line(&format!("{} CLASSIFY-NUMBER", num))?;
        print!("{}", vm.get_output());
        vm.clear_output();
        println!();
    }
    println!();
    
    // Example 2: Nested loops with multiple indices
    println!("2. Multiplication Table using Nested Loops:");
    println!("   Using I and J loop indices:");
    
    let mult_table = r#"
        : MULTIPLICATION-TABLE
          5 1 DO 
            5 1 DO 
              I J * 3 .R SPACE
            LOOP 
            CR 
          LOOP ;
    "#;
    
    vm.execute_program(mult_table)?;
    vm.execute_line("MULTIPLICATION-TABLE")?;
    print!("{}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 3: Triple nested loops with I, J, K
    println!("3. Three-Dimensional Array Access:");
    println!("   Using I, J, K for 3D coordinates:");
    
    let triple_loop = r#"
        : 3D-COORDINATES
          3 0 DO 
            3 0 DO 
              3 0 DO 
                .\" (\" I . .\" ,\" J . .\" ,\" K . .\" ) \"
              LOOP 
            LOOP 
            CR
          LOOP ;
    "#;
    
    vm.execute_program(triple_loop)?;
    vm.execute_line("3D-COORDINATES")?;
    print!("{}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 4: Conditional loops with LEAVE
    println!("4. Search Algorithm with Early Exit:");
    println!("   Finding first number divisible by 7:");
    
    let search_algorithm = r#"
        : FIND-FIRST-DIVISIBLE-BY-7
          100 0 DO 
            I 7 MOD 0= IF 
              .\" Found: \" I . CR
              LEAVE 
            THEN 
          LOOP ;
    "#;
    
    vm.execute_program(search_algorithm)?;
    vm.execute_line("FIND-FIRST-DIVISIBLE-BY-7")?;
    print!("{}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 5: Complex state machine
    println!("5. Simple State Machine - Traffic Light:");
    println!("   Cycling through traffic light states:");
    
    let state_machine = r#"
        : TRAFFIC-LIGHT ( state -- new-state )
          DUP 0= IF 
            .\" RED \" DROP 1 
          ELSE 
            DUP 1 = IF 
              .\" GREEN \" DROP 2 
            ELSE 
              DUP 2 = IF 
                .\" YELLOW \" DROP 0 
              ELSE 
                .\" UNKNOWN \" 
              THEN 
            THEN 
          THEN ;
        
        : RUN-TRAFFIC-LIGHT
          0 \ Initial state: RED
          10 0 DO 
            TRAFFIC-LIGHT 
          LOOP 
          DROP ;
    "#;
    
    vm.execute_program(state_machine)?;
    vm.execute_line("RUN-TRAFFIC-LIGHT")?;
    print!("{}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 6: Fibonacci using loops instead of recursion
    println!("6. Fibonacci Sequence using Loops:");
    println!("   Computing first 10 Fibonacci numbers:");
    
    let fibonacci_loop = r#"
        : FIBONACCI-LOOP ( n -- )
          DUP 1 <= IF 
            . 
          ELSE 
            0 1 ROT 1 - 0 DO 
              OVER OVER + 
              ROT DROP 
            LOOP 
            DROP . 
          THEN ;
        
        : FIBONACCI-SEQUENCE
          10 0 DO 
            I FIBONACCI-LOOP SPACE
          LOOP ;
    "#;
    
    vm.execute_program(fibonacci_loop)?;
    vm.execute_line("FIBONACCI-SEQUENCE")?;
    print!("{}", vm.get_output());
    vm.clear_output();
    println!();
    
    // Example 7: Prime number sieve
    println!("7. Prime Number Detection:");
    println!("   Finding primes up to 30:");
    
    let prime_detector = r#"
        : IS-PRIME ( n -- flag )
          DUP 2 < IF 
            DROP 0 
          ELSE 
            DUP 2 = IF 
              DROP -1 
            ELSE 
              DUP 2 MOD 0= IF 
                DROP 0 
              ELSE 
                DUP DUP 3 SWAP 
                -1 SWAP 3 DO 
                  OVER I MOD 0= IF 
                    ROT DROP 0 ROT 
                    LEAVE 
                  THEN 
                  2 +LOOP 
                DROP 
              THEN 
            THEN 
          THEN ;
        
        : FIND-PRIMES
          30 2 DO 
            I IS-PRIME IF 
              I . SPACE 
            THEN 
          LOOP ;
    "#;
    
    vm.execute_program(prime_detector)?;
    vm.execute_line("FIND-PRIMES")?;
    print!("{}", vm.get_output());
    vm.clear_output();
    println!();
    
    println!("=== Advanced Control Structures Complete ===");
    
    Ok(())
}