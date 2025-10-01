//! Performance demonstration and benchmarking examples
//!
//! # HOW TO RUN THIS EXAMPLE:
//! ```bash
//! # From the project root directory:
//! cargo run --example performance_demo --release
//!
//! # Or compile and run separately:
//! cargo build --example performance_demo --release
//! ./target/release/examples/performance_demo
//!
//! # For best performance results, always use --release flag
//! ```
//!
//! # WHAT THIS EXAMPLE DEMONSTRATES:
//! - Performance benchmarking of different Forth operations
//! - Stack operation throughput measurements
//! - Mathematical computation performance
//! - Loop and iteration performance characteristics
//! - Memory usage optimization techniques
//!
//! # LEARNING OBJECTIVES:
//! - Understand performance characteristics of Forth operations
//! - Learn to measure and optimize Forth code
//! - See the impact of different programming patterns
//! - Practice performance-conscious programming
//!
//! # PRACTICAL USE CASES:
//! - Embedded system optimization
//! - Real-time system performance validation
//! - Algorithm comparison and selection
//! - Production system performance monitoring

use rforth::core::vm::ForthVM;
use rforth::ForthResult;
use std::time::{Duration, Instant};

fn main() -> ForthResult {
    println!("=== rForth Performance Demonstration ===\n");
    
    // Example 1: Basic operation benchmarks
    println!("1. Basic Operation Performance:");
    benchmark_basic_operations()?;
    println!();
    
    // Example 2: Stack operation performance
    println!("2. Stack Operation Performance:");
    benchmark_stack_operations()?;
    println!();
    
    // Example 3: Mathematical computation performance
    println!("3. Mathematical Computation Performance:");
    benchmark_math_operations()?;
    println!();
    
    // Example 4: Loop performance
    println!("4. Loop Performance Analysis:");
    benchmark_loop_performance()?;
    println!();
    
    // Example 5: Word call overhead
    println!("5. Word Call Overhead Analysis:");
    benchmark_word_calls()?;
    println!();
    
    // Example 6: Complex algorithm performance
    println!("6. Complex Algorithm Performance:");
    benchmark_algorithms()?;
    println!();
    
    println!("=== Performance Demonstration Complete ===");
    
    Ok(())
}

fn benchmark_basic_operations() -> ForthResult {
    let mut vm = ForthVM::new();
    
    let operations = vec![
        ("Literal push", "42", 10000),
        ("Addition", "21 21 +", 5000),
        ("Multiplication", "6 7 *", 5000),
        ("Division", "84 2 /", 5000),
        ("Stack drop", "42 DROP", 5000),
        ("Stack duplicate", "42 DUP DROP DROP", 5000),
    ];
    
    for (name, code, iterations) in operations {
        vm.execute_line("CLEAR")?;
        
        let start = Instant::now();
        for _ in 0..iterations {
            vm.execute_line(code)?;
        }
        let duration = start.elapsed();
        
        let ops_per_sec = iterations as f64 / duration.as_secs_f64();
        let ns_per_op = duration.as_nanos() as f64 / iterations as f64;
        
        println!("   {:<20} {:>8.0} ops/sec  {:>6.1} ns/op", 
                 name, ops_per_sec, ns_per_op);
    }
    
    Ok(())
}

fn benchmark_stack_operations() -> ForthResult {
    let mut vm = ForthVM::new();
    
    let stack_ops = vec![
        ("DUP operation", "1 DUP DROP DROP", 5000),
        ("SWAP operation", "1 2 SWAP DROP DROP", 5000),
        ("ROT operation", "1 2 3 ROT DROP DROP DROP", 3000),
        ("OVER operation", "1 2 OVER DROP DROP DROP", 5000),
        ("Deep stack access", "1 2 3 4 5 4 PICK DROP DROP DROP DROP DROP DROP", 2000),
    ];
    
    for (name, code, iterations) in stack_ops {
        vm.execute_line("CLEAR")?;
        
        let start = Instant::now();
        for _ in 0..iterations {
            vm.execute_line(code)?;
        }
        let duration = start.elapsed();
        
        let ops_per_sec = iterations as f64 / duration.as_secs_f64();
        
        println!("   {:<20} {:>8.0} ops/sec", name, ops_per_sec);
    }
    
    Ok(())
}

fn benchmark_math_operations() -> ForthResult {
    let mut vm = ForthVM::new();
    
    // Define some mathematical functions for testing
    let math_defs = r#"
        : SQUARE DUP * ;
        : CUBE DUP SQUARE * ;
        : FACTORIAL-ITER ( n -- n! )
          1 SWAP 1+ 1 DO I * LOOP ;
    "#;
    
    vm.execute_program(math_defs)?;
    
    let math_ops = vec![
        ("Square calculation", "5 SQUARE DROP", 5000),
        ("Cube calculation", "5 CUBE DROP", 3000),
        ("Factorial (iterative)", "5 FACTORIAL-ITER DROP", 2000),
        ("GCD calculation", "48 18", "BEGIN DUP 0<> WHILE DUP ROT SWAP MOD REPEAT DROP DROP", 1000),
        ("Power calculation", "2 10", "1 SWAP 0 DO OVER * LOOP SWAP DROP DROP", 1000),
    ];
    
    for item in math_ops {
        vm.execute_line("CLEAR")?;
        
        let (name, setup, code, iterations) = match item {
            (name, code, _, iterations) if code.contains(' ') => {
                let parts: Vec<&str> = code.split(' ').collect();
                (name, parts[0], parts[1..].join(" "), iterations)
            }
            (name, setup, code, iterations) => (name, setup, code.to_string(), iterations),
        };
        
        let start = Instant::now();
        for _ in 0..iterations {
            vm.execute_line(setup)?;
            vm.execute_line(&code)?;
        }
        let duration = start.elapsed();
        
        let ops_per_sec = iterations as f64 / duration.as_secs_f64();
        
        println!("   {:<20} {:>8.0} ops/sec", name, ops_per_sec);
    }
    
    Ok(())
}

fn benchmark_loop_performance() -> ForthResult {
    let mut vm = ForthVM::new();
    
    // Define loop benchmarks
    let loop_defs = r#"
        : EMPTY-LOOP ( n -- )
          0 DO LOOP ;
        
        : SIMPLE-LOOP ( n -- )
          0 DO I DROP LOOP ;
        
        : MATH-LOOP ( n -- sum )
          0 SWAP 0 DO I + LOOP ;
        
        : NESTED-LOOP ( n -- )
          DUP 0 DO 
            DUP 0 DO 
              I J + DROP 
            LOOP 
          LOOP 
          DROP ;
    "#;
    
    vm.execute_program(loop_defs)?;
    
    println!("   Loop Performance (1000 iterations each):");
    
    let loop_tests = vec![
        ("Empty loop", "1000 EMPTY-LOOP"),
        ("Simple loop", "1000 SIMPLE-LOOP"),
        ("Math loop", "1000 MATH-LOOP DROP"),
        ("Nested loop (10x10)", "10 NESTED-LOOP"),
    ];
    
    for (name, code) in loop_tests {
        vm.execute_line("CLEAR")?;
        
        let start = Instant::now();
        vm.execute_line(code)?;
        let duration = start.elapsed();
        
        println!("   {:<20} {:>8.2} ms", name, duration.as_millis());
    }
    
    Ok(())
}

fn benchmark_word_calls() -> ForthResult {
    let mut vm = ForthVM::new();
    
    // Define words with different complexities
    let word_defs = r#"
        : SIMPLE-WORD 1 + ;
        : MEDIUM-WORD DUP * 2 + ;
        : COMPLEX-WORD DUP DUP * SWAP 2 * + 1 + ;
        : RECURSIVE-WORD DUP 1 <= IF DROP 1 ELSE DUP 1 - RECURSIVE-WORD * THEN ;
    "#;
    
    vm.execute_program(word_defs)?;
    
    let word_tests = vec![
        ("Direct arithmetic", "5 1 + DROP", 5000),
        ("Simple word call", "5 SIMPLE-WORD DROP", 5000),
        ("Medium word call", "5 MEDIUM-WORD DROP", 3000),
        ("Complex word call", "5 COMPLEX-WORD DROP", 2000),
        ("Recursive call (depth 5)", "5 RECURSIVE-WORD DROP", 1000),
    ];
    
    for (name, code, iterations) in word_tests {
        vm.execute_line("CLEAR")?;
        
        let start = Instant::now();
        for _ in 0..iterations {
            vm.execute_line(code)?;
        }
        let duration = start.elapsed();
        
        let ops_per_sec = iterations as f64 / duration.as_secs_f64();
        
        println!("   {:<25} {:>8.0} ops/sec", name, ops_per_sec);
    }
    
    Ok(())
}

fn benchmark_algorithms() -> ForthResult {
    let mut vm = ForthVM::new();
    
    // Define algorithms for testing
    let algorithm_defs = r#"
        : BUBBLE-SORT-STEP ( ... n -- ... flag )
          0 ROT 1 - 0 DO 
            I 1 + PICK I 2 + PICK < IF 
              I 1 + ROLL I 2 + ROLL 
              DROP -1 ROT 
            THEN 
          LOOP ;
        
        : FIBONACCI-ITER ( n -- fib-n )
          DUP 2 < IF 
            \ fib(0)=0, fib(1)=1
          ELSE 
            0 1 ROT 1 - 0 DO 
              OVER + SWAP 
            LOOP 
            DROP 
          THEN ;
        
        : PRIME-CHECK ( n -- flag )
          DUP 2 < IF 
            DROP 0 
          ELSE 
            DUP 2 = IF 
              DROP -1 
            ELSE 
              -1 SWAP DUP DUP 3 SWAP 
              BEGIN 
                DUP DUP * 3 PICK <= 
              WHILE 
                3 PICK OVER MOD 0= IF 
                  2DROP 2DROP 0 EXIT 
                THEN 
                2 + 
              REPEAT 
              2DROP DROP 
            THEN 
          THEN ;
    "#;
    
    vm.execute_program(algorithm_defs)?;
    
    println!("   Algorithm Performance:");
    
    let algorithm_tests = vec![
        ("Fibonacci(20)", "20 FIBONACCI-ITER DROP", 1000),
        ("Prime check (97)", "97 PRIME-CHECK DROP", 500),
        ("Prime check (100)", "100 PRIME-CHECK DROP", 500),
    ];
    
    for (name, code, iterations) in algorithm_tests {
        vm.execute_line("CLEAR")?;
        
        let start = Instant::now();
        for _ in 0..iterations {
            vm.execute_line(code)?;
        }
        let duration = start.elapsed();
        
        let ops_per_sec = iterations as f64 / duration.as_secs_f64();
        let avg_time_ms = duration.as_millis() as f64 / iterations as f64;
        
        println!("   {:<20} {:>8.0} ops/sec  {:>6.3} ms/op", 
                 name, ops_per_sec, avg_time_ms);
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_basic_benchmark_functionality() {
        // Just verify benchmarks can run without panicking
        assert!(benchmark_basic_operations().is_ok());
        assert!(benchmark_stack_operations().is_ok());
        assert!(benchmark_math_operations().is_ok());
    }
    
    #[test]
    fn test_performance_is_reasonable() {
        let mut vm = ForthVM::new();
        
        // Test that basic operations complete in reasonable time
        let start = Instant::now();
        for _ in 0..1000 {
            vm.execute_line("42 21 + DROP").unwrap();
        }
        let duration = start.elapsed();
        
        // Should complete 1000 operations in less than 1 second
        assert!(duration < Duration::from_secs(1));
    }
}