//! Performance Benchmarks
//!
//! This module provides comprehensive performance benchmarks for rForth
//! to validate production-level performance characteristics.

use rforth::core::vm::ForthVM;
use rforth::ForthError;
use std::time::{Instant, Duration};

/// Performance metrics structure
#[derive(Debug)]
struct PerformanceMetrics {
    operations_per_second: f64,
    total_time: Duration,
    operation_count: u64,
    memory_usage: usize,
}

impl PerformanceMetrics {
    fn new(operation_count: u64, total_time: Duration, memory_usage: usize) -> Self {
        let ops_per_sec = operation_count as f64 / total_time.as_secs_f64();
        Self {
            operations_per_second: ops_per_sec,
            total_time,
            operation_count,
            memory_usage,
        }
    }
}

/// Benchmark basic arithmetic operations
#[test]
fn benchmark_arithmetic_operations() {
    let mut vm = ForthVM::new_minimal();
    
    let operations = [
        ("Addition", "1 2 +"),
        ("Subtraction", "5 3 -"),
        ("Multiplication", "4 6 *"),
        ("Division", "20 4 /"),
        ("Modulo", "17 5 MOD"),
    ];
    
    for (name, operation) in &operations {
        vm.reset();
        
        let iterations = 10000;
        let start_time = Instant::now();
        
        for _ in 0..iterations {
            vm.execute_line(operation).unwrap();
            vm.execute_line("DROP").unwrap(); // Keep stack clean
        }
        
        let elapsed = start_time.elapsed();
        let metrics = PerformanceMetrics::new(iterations, elapsed, vm.system_info().dictionary_size);
        
        println!("{} benchmark: {:.0} ops/sec, {:?} total", 
                name, metrics.operations_per_second, metrics.total_time);
        
        // Performance assertions
        assert!(metrics.operations_per_second > 1000.0, 
               "{} too slow: {:.0} ops/sec", name, metrics.operations_per_second);
    }
}

/// Benchmark stack operations performance
#[test]
fn benchmark_stack_operations() {
    let mut vm = ForthVM::new_minimal();
    
    let stack_ops = [
        ("DUP", "42 DUP DROP"),
        ("SWAP", "1 2 SWAP DROP DROP"),
        ("ROT", "1 2 3 ROT DROP DROP DROP"),
        ("OVER", "1 2 OVER DROP DROP DROP"),
        ("DROP", "42 DROP"),
    ];
    
    for (name, operation) in &stack_ops {
        vm.reset();
        
        let iterations = 10000;
        let start_time = Instant::now();
        
        for _ in 0..iterations {
            vm.execute_line(operation).unwrap();
        }
        
        let elapsed = start_time.elapsed();
        let metrics = PerformanceMetrics::new(iterations, elapsed, 0);
        
        println!("{} benchmark: {:.0} ops/sec", name, metrics.operations_per_second);
        
        assert!(metrics.operations_per_second > 5000.0,
               "{} too slow: {:.0} ops/sec", name, metrics.operations_per_second);
    }
}

/// Benchmark memory operations
#[test]
fn benchmark_memory_operations() {
    let mut vm = ForthVM::new_minimal();
    
    let memory_setup = r#"
        VARIABLE BENCH-VAR
        CREATE BENCH-ARRAY 100 CELLS ALLOT
    "#;
    vm.execute_program(memory_setup).unwrap();
    
    // Benchmark variable access
    let iterations = 5000;
    let start_time = Instant::now();
    
    for i in 0..iterations {
        vm.execute_line(&format!("{} BENCH-VAR !", i)).unwrap();
        vm.execute_line("BENCH-VAR @ DROP").unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations * 2, elapsed, 0); // 2 ops per iteration
    
    println!("Variable access benchmark: {:.0} ops/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 2000.0);
    
    // Benchmark array access
    vm.reset();
    vm.execute_program(memory_setup).unwrap();
    
    let start_time = Instant::now();
    for i in 0..iterations {
        let index = i % 100;
        vm.execute_line(&format!("{} BENCH-ARRAY {} CELLS + !", i, index)).unwrap();
        vm.execute_line(&format!("BENCH-ARRAY {} CELLS + @ DROP", index)).unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations * 2, elapsed, 0);
    
    println!("Array access benchmark: {:.0} ops/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 1000.0);
}

/// Benchmark control flow operations
#[test]
fn benchmark_control_flow() {
    let mut vm = ForthVM::new_minimal();
    
    // Benchmark IF-THEN-ELSE
    let if_program = r#"
        : BENCH-IF ( flag -- )
            IF 42 ELSE 0 THEN DROP
        ;
    "#;
    vm.execute_program(if_program).unwrap();
    
    let iterations = 5000;
    let start_time = Instant::now();
    
    for i in 0..iterations {
        let flag = if i % 2 == 0 { "-1" } else { "0" };
        vm.execute_line(&format!("{} BENCH-IF", flag)).unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations, elapsed, 0);
    
    println!("IF-THEN-ELSE benchmark: {:.0} ops/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 2000.0);
    
    // Benchmark DO-LOOP
    let loop_program = r#"
        : BENCH-LOOP ( n -- )
            0 DO I DROP LOOP
        ;
    "#;
    vm.execute_program(loop_program).unwrap();
    
    let loop_iterations = 100;
    let outer_iterations = 100;
    let start_time = Instant::now();
    
    for _ in 0..outer_iterations {
        vm.execute_line(&format!("{} BENCH-LOOP", loop_iterations)).unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let total_ops = outer_iterations * loop_iterations;
    let metrics = PerformanceMetrics::new(total_ops, elapsed, 0);
    
    println!("DO-LOOP benchmark: {:.0} ops/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 5000.0);
}

/// Benchmark word definition and calling
#[test]
fn benchmark_word_operations() {
    let mut vm = ForthVM::new_minimal();
    
    // Define a hierarchy of words
    let word_program = r#"
        : LEAF-WORD ( n -- n+1 )
            1 +
        ;
        
        : MID-WORD ( n -- n+2 )
            LEAF-WORD LEAF-WORD
        ;
        
        : TOP-WORD ( n -- n+4 )
            MID-WORD MID-WORD
        ;
    "#;
    vm.execute_program(word_program).unwrap();
    
    let iterations = 2000;
    let start_time = Instant::now();
    
    for _ in 0..iterations {
        vm.execute_line("0 TOP-WORD DROP").unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations, elapsed, 0);
    
    println!("Word calling benchmark: {:.0} ops/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 1000.0);
}

/// Benchmark recursive operations
#[test]
fn benchmark_recursion() {
    let mut vm = ForthVM::new_minimal();
    
    let recursive_program = r#"
        : FACTORIAL ( n -- n! )
            DUP 1 <= IF DROP 1 EXIT THEN
            DUP 1 - FACTORIAL *
        ;
        
        : FIBONACCI ( n -- fib(n) )
            DUP 2 < IF EXIT THEN
            DUP 1 - FIBONACCI
            SWAP 2 - FIBONACCI +
        ;
    "#;
    vm.execute_program(recursive_program).unwrap();
    
    // Benchmark factorial (iterative-like recursion)
    let iterations = 100;
    let start_time = Instant::now();
    
    for _ in 0..iterations {
        vm.execute_line("10 FACTORIAL DROP").unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations, elapsed, 0);
    
    println!("Factorial recursion benchmark: {:.0} ops/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 500.0);
    
    // Benchmark fibonacci (exponential recursion)
    let iterations = 20;
    let start_time = Instant::now();
    
    for _ in 0..iterations {
        vm.execute_line("15 FIBONACCI DROP").unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations, elapsed, 0);
    
    println!("Fibonacci recursion benchmark: {:.0} ops/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 10.0);
}

/// Benchmark string and I/O operations
#[test]
fn benchmark_io_operations() {
    let mut vm = ForthVM::new_minimal();
    
    // Benchmark numeric output
    let iterations = 1000;
    let start_time = Instant::now();
    
    for i in 0..iterations {
        vm.execute_line(&format!("{} .", i)).unwrap();
        vm.clear_output(); // Prevent output buffer growth
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations, elapsed, 0);
    
    println!("Numeric output benchmark: {:.0} ops/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 500.0);
    
    // Benchmark character output
    let start_time = Instant::now();
    for i in 0..iterations {
        let char_code = 65 + (i % 26); // A-Z
        vm.execute_line(&format!("{} EMIT", char_code)).unwrap();
        vm.clear_output();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations, elapsed, 0);
    
    println!("Character output benchmark: {:.0} ops/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 1000.0);
}

/// Benchmark complex algorithms
#[test]
fn benchmark_complex_algorithms() {
    let mut vm = ForthVM::new_minimal();
    
    // Bubble sort algorithm
    let sort_program = r#"
        CREATE SORT-ARRAY 20 CELLS ALLOT
        
        : INIT-ARRAY ( -- )
            20 0 DO
                20 I - SORT-ARRAY I CELLS + !
            LOOP
        ;
        
        : BUBBLE-SORT ( -- )
            19 0 DO
                19 I - 0 DO
                    SORT-ARRAY I CELLS + @
                    SORT-ARRAY I 1 + CELLS + @
                    > IF
                        SORT-ARRAY I CELLS + @
                        SORT-ARRAY I 1 + CELLS + @
                        SORT-ARRAY I CELLS + !
                        SORT-ARRAY I 1 + CELLS + !
                    THEN
                LOOP
            LOOP
        ;
    "#;
    vm.execute_program(sort_program).unwrap();
    
    let iterations = 50;
    let start_time = Instant::now();
    
    for _ in 0..iterations {
        vm.execute_line("INIT-ARRAY").unwrap();
        vm.execute_line("BUBBLE-SORT").unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations, elapsed, 0);
    
    println!("Bubble sort benchmark: {:.0} sorts/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 10.0);
    
    // Prime checking algorithm
    let prime_program = r#"
        : IS-PRIME ( n -- flag )
            DUP 2 < IF DROP 0 EXIT THEN
            DUP 2 = IF DROP -1 EXIT THEN
            DUP 2 MOD 0= IF DROP 0 EXIT THEN
            
            DUP 3
            BEGIN
                2DUP DUP * <=
            WHILE
                2DUP MOD 0= IF
                    2DROP DROP 0 EXIT
                THEN
                2 +
            REPEAT
            2DROP DROP -1
        ;
    "#;
    vm.execute_program(prime_program).unwrap();
    
    let iterations = 100;
    let start_time = Instant::now();
    
    for i in 0..iterations {
        let n = 1000 + i;
        vm.execute_line(&format!("{} IS-PRIME DROP", n)).unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations, elapsed, 0);
    
    println!("Prime checking benchmark: {:.0} checks/sec", metrics.operations_per_second);
    assert!(metrics.operations_per_second > 50.0);
}

/// Memory usage benchmark
#[test]
fn benchmark_memory_usage() {
    let mut vm = ForthVM::new_minimal();
    
    let initial_info = vm.system_info();
    println!("Initial memory usage: {} bytes", initial_info.dictionary_size);
    
    // Create many words
    for i in 0..100 {
        let word_def = format!(": WORD{} {} ; ", i, i);
        vm.execute_line(&word_def).unwrap();
    }
    
    let after_words = vm.system_info();
    let words_memory = after_words.dictionary_size - initial_info.dictionary_size;
    println!("Memory for 100 words: {} bytes ({} bytes/word)", 
             words_memory, words_memory / 100);
    
    // Create large data structures
    vm.execute_line("CREATE BIG-DATA 1000 CELLS ALLOT").unwrap();
    
    let after_data = vm.system_info();
    let data_memory = after_data.dictionary_size - after_words.dictionary_size;
    println!("Memory for 1000 cells: {} bytes", data_memory);
    
    // Verify reasonable memory usage
    assert!(words_memory < 10000); // Should be reasonable for 100 simple words
    assert!(data_memory >= 1000 * 4); // At least 4 bytes per cell
}

/// Throughput benchmark with mixed operations
#[test]
fn benchmark_mixed_throughput() {
    let mut vm = ForthVM::new_minimal();
    
    let mixed_program = r#"
        VARIABLE COUNTER
        CREATE DATA-ARRAY 50 CELLS ALLOT
        
        : MIXED-OPERATIONS ( -- )
            \ Arithmetic
            COUNTER @ DUP * 100 MOD
            
            \ Memory operations
            DUP DATA-ARRAY COUNTER @ 50 MOD CELLS + !
            
            \ Stack operations
            DUP DUP SWAP DROP
            
            \ Control flow
            DUP 50 > IF 1 - THEN
            
            \ Update counter
            COUNTER ! COUNTER @ 1 + COUNTER !
        ;
    "#;
    vm.execute_program(mixed_program).unwrap();
    
    vm.execute_line("0 COUNTER !").unwrap();
    
    let iterations = 1000;
    let start_time = Instant::now();
    
    for _ in 0..iterations {
        vm.execute_line("MIXED-OPERATIONS").unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations, elapsed, vm.system_info().dictionary_size);
    
    println!("Mixed operations benchmark: {:.0} ops/sec", metrics.operations_per_second);
    println!("Average time per operation: {:.2} μs", 
             elapsed.as_micros() as f64 / iterations as f64);
    
    assert!(metrics.operations_per_second > 500.0);
}

/// Scalability benchmark
#[test]
fn benchmark_scalability() {
    println!("Scalability benchmark results:");
    
    let test_sizes = [100, 500, 1000, 2000];
    
    for &size in &test_sizes {
        let mut vm = ForthVM::new_minimal();
        
        // Create computation that scales with size
        let scale_program = format!(r#"
            : SCALE-TEST ( -- )
                {} 0 DO
                    I DUP * 1000 MOD DROP
                LOOP
            ;
        "#, size);
        
        vm.execute_program(&scale_program).unwrap();
        
        let iterations = 10;
        let start_time = Instant::now();
        
        for _ in 0..iterations {
            vm.execute_line("SCALE-TEST").unwrap();
        }
        
        let elapsed = start_time.elapsed();
        let ops_per_sec = iterations as f64 / elapsed.as_secs_f64();
        let time_per_op = elapsed.as_micros() as f64 / iterations as f64;
        
        println!("Size {}: {:.0} ops/sec, {:.0} μs/op", 
                size, ops_per_sec, time_per_op);
        
        // Verify that performance doesn't degrade unreasonably with scale
        assert!(time_per_op < size as f64 * 10.0); // Linear scaling tolerance
    }
}

/// Real-time performance benchmark
#[test]
fn benchmark_real_time_characteristics() {
    let mut vm = ForthVM::new_minimal();
    
    let rt_program = r#"
        : RT-TASK ( -- duration )
            \ Simulate a real-time task with predictable work
            100 0 DO
                I DUP * DROP
            LOOP
        ;
    "#;
    vm.execute_program(rt_program).unwrap();
    
    let mut execution_times = Vec::new();
    let iterations = 100;
    
    for _ in 0..iterations {
        let start = Instant::now();
        vm.execute_line("RT-TASK").unwrap();
        let elapsed = start.elapsed();
        execution_times.push(elapsed.as_micros());
    }
    
    // Calculate statistics
    execution_times.sort();
    let min_time = execution_times[0];
    let max_time = execution_times[iterations - 1];
    let median_time = execution_times[iterations / 2];
    let avg_time: u128 = execution_times.iter().sum::<u128>() / iterations as u128;
    
    // Calculate jitter (variation)
    let jitter = max_time - min_time;
    let jitter_percent = (jitter as f64 / avg_time as f64) * 100.0;
    
    println!("Real-time characteristics:");
    println!("  Average: {} μs", avg_time);
    println!("  Median:  {} μs", median_time);
    println!("  Min:     {} μs", min_time);
    println!("  Max:     {} μs", max_time);
    println!("  Jitter:  {} μs ({:.1}%)", jitter, jitter_percent);
    
    // Real-time requirements: low jitter is crucial
    assert!(jitter_percent < 50.0, "Jitter too high: {:.1}%", jitter_percent);
    assert!(max_time < avg_time * 2, "Maximum time too high");
}

/// Overall performance summary
#[test]
fn benchmark_performance_summary() {
    let mut vm = ForthVM::new_minimal();
    
    // Combined benchmark representing typical usage
    let summary_program = r#"
        VARIABLE PERF-VAR
        CREATE PERF-ARRAY 10 CELLS ALLOT
        
        : TYPICAL-WORK ( -- )
            \ Typical Forth operations mix
            42 PERF-VAR !               \ Memory write
            PERF-VAR @ 2 *              \ Memory read + arithmetic
            DUP 100 > IF                \ Conditional
                10 -                    \ Arithmetic
            ELSE
                5 +                     \ Arithmetic
            THEN
            PERF-ARRAY 3 CELLS + !      \ Array access
            10 0 DO                     \ Loop
                I 2 * DROP              \ Simple computation
            LOOP
        ;
    "#;
    
    vm.execute_program(summary_program).unwrap();
    
    let iterations = 1000;
    let start_time = Instant::now();
    
    for _ in 0..iterations {
        vm.execute_line("TYPICAL-WORK").unwrap();
    }
    
    let elapsed = start_time.elapsed();
    let metrics = PerformanceMetrics::new(iterations, elapsed, vm.system_info().dictionary_size);
    
    println!("\n=== PERFORMANCE SUMMARY ===");
    println!("Typical operations: {:.0} ops/sec", metrics.operations_per_second);
    println!("Average time per operation: {:.2} μs", 
             elapsed.as_micros() as f64 / iterations as f64);
    println!("Total memory usage: {} bytes", metrics.memory_usage);
    println!("VM Status: {}", if vm.is_running() { "Running" } else { "Stopped" });
    
    // Final performance assertion
    assert!(metrics.operations_per_second > 1000.0, 
           "Overall performance too slow: {:.0} ops/sec", metrics.operations_per_second);
    
    println!("=== PERFORMANCE TESTS PASSED ===");
}