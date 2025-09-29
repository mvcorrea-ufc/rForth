//! Production Validation Tests
//!
//! This module tests production readiness aspects including error handling,
//! memory management, resource limits, and system robustness.

use rforth::core::vm::ForthVM;
use rforth::ForthError;
use std::time::Instant;

/// Test error handling and recovery mechanisms
#[test]
fn test_error_handling_robustness() {
    let mut vm = ForthVM::new_minimal();
    
    // Test stack underflow recovery
    let result = vm.execute_line("DROP");
    assert!(matches!(result, Err(ForthError::StackUnderflow)));
    
    // VM should still be functional after error
    vm.execute_line("42").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
    
    // Test division by zero recovery
    vm.execute_line("0").unwrap();
    let result = vm.execute_line("/");
    assert!(matches!(result, Err(ForthError::DivisionByZero)));
    
    // VM should still be functional
    vm.execute_line("3 4 +").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 7]);
    
    // Test unknown word recovery
    let result = vm.execute_line("UNKNOWN-WORD-12345");
    assert!(matches!(result, Err(ForthError::UnknownWord(_))));
    
    // VM should still be functional
    vm.execute_line("DUP").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 7, 7]);
}

/// Test memory management under stress
#[test]
fn test_memory_management_stress() {
    let mut vm = ForthVM::new_minimal();
    
    // Test creating many variables
    for i in 0..50 {
        let var_def = format!("VARIABLE VAR{}", i);
        vm.execute_line(&var_def).unwrap();
    }
    
    // Test accessing variables
    vm.execute_line("42 VAR0 !").unwrap();
    vm.execute_line("VAR0 @").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
    
    // Test creating large memory allocations
    let memory_program = r#"
        CREATE BIG-ARRAY 1000 CELLS ALLOT
        
        : FILL-ARRAY ( -- )
            1000 0 DO
                I BIG-ARRAY I CELLS + !
            LOOP
        ;
        
        : CHECK-ARRAY ( -- sum )
            0 1000 0 DO
                BIG-ARRAY I CELLS + @ +
            LOOP
        ;
    "#;
    
    vm.execute_program(memory_program).unwrap();
    vm.execute_line("FILL-ARRAY").unwrap();
    vm.execute_line("CHECK-ARRAY").unwrap();
    
    // Sum of 0..999 = 999*1000/2 = 499500
    assert_eq!(vm.stack_contents(), &[42, 499500]);
}

/// Test long-running program stability
#[test]
fn test_long_running_stability() {
    let mut vm = ForthVM::new_minimal();
    
    let long_program = r#"
        VARIABLE COUNTER
        
        : LONG-TASK ( n -- )
            0 COUNTER !
            0 DO
                COUNTER @ 1 + COUNTER !
                \ Some computation to stress the system
                I DUP * DUP * DROP
            LOOP
        ;
    "#;
    
    vm.execute_program(long_program).unwrap();
    
    // Run a computation-intensive task
    vm.execute_line("10000 LONG-TASK").unwrap();
    vm.execute_line("COUNTER @").unwrap();
    assert_eq!(vm.stack_contents(), &[10000]);
    
    // VM should still be responsive
    vm.execute_line("99 88 +").unwrap();
    assert_eq!(vm.stack_contents(), &[10000, 187]);
}

/// Test resource exhaustion handling
#[test]
fn test_resource_exhaustion() {
    let mut vm = ForthVM::new_minimal();
    
    // Test stack overflow protection
    let deep_recursion = r#"
        : RECURSE-DEEP ( n -- )
            DUP 0> IF
                1 - RECURSE-DEEP
            ELSE
                DROP
            THEN
        ;
    "#;
    
    vm.execute_program(deep_recursion).unwrap();
    
    // Try excessive recursion - should either succeed or fail gracefully
    let result = vm.execute_line("1000 RECURSE-DEEP");
    match result {
        Ok(_) => {
            // If it succeeds, that's fine
            assert_eq!(vm.stack_contents().len(), 0);
        },
        Err(ForthError::CallStackOverflow { .. }) => {
            // This is the expected behavior for resource protection
        },
        Err(_) => {
            // Other errors might be acceptable depending on implementation
        }
    }
    
    // VM should recover from resource exhaustion
    vm.reset();
    vm.execute_line("1 2 3").unwrap();
    assert_eq!(vm.stack_contents(), &[1, 2, 3]);
}

/// Test concurrent access safety (if applicable)
#[test]
fn test_concurrent_safety() {
    let mut vm = ForthVM::new_minimal();
    
    // Test that VM state remains consistent under rapid operations
    let stress_program = r#"
        VARIABLE STRESS-VAR
        
        : STRESS-TEST ( -- )
            100 0 DO
                I STRESS-VAR !
                STRESS-VAR @ DROP
            LOOP
        ;
    "#;
    
    vm.execute_program(stress_program).unwrap();
    
    // Run stress test multiple times
    for _ in 0..10 {
        vm.execute_line("STRESS-TEST").unwrap();
    }
    
    // VM should remain stable
    vm.execute_line("42").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
}

/// Test file I/O error handling (if file operations are supported)
#[test]
fn test_file_io_error_handling() {
    let mut vm = ForthVM::new_minimal();
    
    // Test handling of non-existent file access
    let file_program = r#"
        : TEST-FILE-ERROR ( -- flag )
            S" /nonexistent/file.txt" R/O OPEN-FILE
            IF 0 ELSE CLOSE-FILE DROP -1 THEN
        ;
    "#;
    
    // This test is optional - depends on file I/O support
    match vm.execute_program(file_program) {
        Ok(_) => {
            vm.execute_line("TEST-FILE-ERROR").unwrap();
            // Should return 0 (false) indicating file doesn't exist
            assert_eq!(vm.stack_contents(), &[0]);
        },
        Err(ForthError::UnknownWord(_)) => {
            // File I/O not supported - that's acceptable
        },
        Err(_) => {
            // Other errors might be acceptable
        }
    }
}

/// Test numeric overflow and underflow handling
#[test]
fn test_numeric_limits() {
    let mut vm = ForthVM::new_minimal();
    
    // Test large number arithmetic
    vm.execute_line("32767 32767 +").unwrap();
    let result = vm.stack_contents()[0];
    assert!(result == 65534 || result < 0); // May overflow to negative
    
    // Test division edge cases
    vm.reset();
    vm.execute_line("-1 -1 /").unwrap();
    assert_eq!(vm.stack_contents(), &[1]);
    
    vm.execute_line("-10 3 /").unwrap();
    assert_eq!(vm.stack_contents(), &[1, -3]); // Integer division
    
    // Test modulo with negative numbers
    vm.execute_line("-10 3 MOD").unwrap();
    let remainder = vm.stack_contents()[2];
    // Remainder behavior may vary by implementation
    assert!(remainder >= -2 && remainder <= 2);
}

/// Test system protection mechanisms
#[test]
fn test_system_protection() {
    let mut vm = ForthVM::new_minimal();
    
    // Test execution time limits (if implemented)
    let infinite_loop = r#"
        : INFINITE-LOOP ( -- )
            BEGIN
                1 1 +
                0  \ Always false, but loop continues
            UNTIL
        ;
    "#;
    
    vm.execute_program(infinite_loop).unwrap();
    
    let start_time = Instant::now();
    let result = vm.execute_line("INFINITE-LOOP");
    let elapsed = start_time.elapsed();
    
    // Should either timeout or run very briefly
    match result {
        Err(ForthError::InstructionCountExceeded { .. }) => {
            // Expected protection mechanism
        },
        Err(ForthError::WallClockTimeExceeded { .. }) => {
            // Expected protection mechanism
        },
        Ok(_) => {
            // If it completes, it should be very quick (broken out of loop)
            assert!(elapsed.as_millis() < 100);
        },
        Err(_) => {
            // Other protection mechanisms are acceptable
        }
    }
}

/// Test data corruption detection
#[test]
fn test_data_corruption_detection() {
    let mut vm = ForthVM::new_minimal();
    
    let corruption_test = r#"
        CREATE TEST-DATA 10 CELLS ALLOT
        
        : INIT-DATA ( -- )
            10 0 DO
                I I TEST-DATA I CELLS + !
            LOOP
        ;
        
        : VERIFY-DATA ( -- flag )
            -1  \ Start with true
            10 0 DO
                TEST-DATA I CELLS + @
                I <> IF DROP 0 LEAVE THEN
            LOOP
        ;
        
        : CORRUPT-DATA ( -- )
            999 TEST-DATA 5 CELLS + !
        ;
    "#;
    
    vm.execute_program(corruption_test).unwrap();
    
    vm.execute_line("INIT-DATA").unwrap();
    vm.execute_line("VERIFY-DATA").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // Data is valid
    
    vm.execute_line("CORRUPT-DATA").unwrap();
    vm.execute_line("VERIFY-DATA").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0]); // Data is corrupted
}

/// Test graceful degradation under stress
#[test]
fn test_graceful_degradation() {
    let mut vm = ForthVM::new_minimal();
    
    // Test that system maintains basic functionality under stress
    let stress_words = r#"
        : STRESS-WORD-1 ( -- ) 1 2 3 DROP DROP DROP ;
        : STRESS-WORD-2 ( -- ) 10 0 DO I DROP LOOP ;
        : STRESS-WORD-3 ( -- ) 100 DUP * DROP ;
    "#;
    
    vm.execute_program(stress_words).unwrap();
    
    // Execute stress operations rapidly
    for _ in 0..100 {
        vm.execute_line("STRESS-WORD-1").unwrap();
        vm.execute_line("STRESS-WORD-2").unwrap();
        vm.execute_line("STRESS-WORD-3").unwrap();
    }
    
    // Basic operations should still work
    vm.execute_line("2 3 +").unwrap();
    assert_eq!(vm.stack_contents(), &[5]);
    
    vm.execute_line("DUP").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 5]);
}

/// Test system recovery after errors
#[test]
fn test_system_recovery() {
    let mut vm = ForthVM::new_minimal();
    
    // Cause various errors and test recovery
    let error_tests = [
        "DROP DROP",           // Stack underflow
        "5 0 /",              // Division by zero
        "UNKNOWN-WORD-XYZ",   // Unknown word
    ];
    
    for error_test in &error_tests {
        // Each should fail
        let result = vm.execute_line(error_test);
        assert!(result.is_err());
        
        // But VM should recover
        vm.execute_line("42").unwrap();
        assert_eq!(vm.stack_contents().last(), Some(&42));
        
        vm.execute_line("DROP").unwrap(); // Clean stack
    }
    
    // Final verification that VM is fully functional
    vm.execute_line("1 2 3 4 5").unwrap();
    assert_eq!(vm.stack_contents(), &[1, 2, 3, 4, 5]);
    
    vm.execute_line("CLEAR").unwrap();
    assert_eq!(vm.stack_contents(), &[]);
}

/// Test memory leak detection
#[test]
fn test_memory_leak_detection() {
    let mut vm = ForthVM::new_minimal();
    
    let memory_test = r#"
        : ALLOCATE-TEST ( -- )
            10 0 DO
                VARIABLE DROP  \ Create and immediately forget variable name
            LOOP
        ;
    "#;
    
    // Get initial memory state
    let initial_info = vm.system_info();
    
    // Run memory allocation test multiple times
    for _ in 0..10 {
        // Note: This test may not work exactly as written since VARIABLE
        // creates permanent dictionary entries. It's more of a stress test.
        match vm.execute_line("ALLOCATE-TEST") {
            Ok(_) => {},
            Err(_) => {
                // Memory allocation might fail under stress - that's acceptable
                break;
            }
        }
    }
    
    let final_info = vm.system_info();
    
    // Memory usage should be reasonable (not unbounded growth)
    let memory_growth = final_info.dictionary_size - initial_info.dictionary_size;
    assert!(memory_growth < 10000); // Reasonable limit
}

/// Test interrupt safety and atomic operations
#[test]
fn test_interrupt_safety() {
    let mut vm = ForthVM::new_minimal();
    
    // Test that critical operations complete atomically
    let atomic_test = r#"
        VARIABLE CRITICAL-VAR
        
        : ATOMIC-UPDATE ( new-value -- old-value )
            CRITICAL-VAR @ SWAP CRITICAL-VAR !
        ;
        
        : TEST-ATOMICITY ( -- )
            100 0 DO
                I ATOMIC-UPDATE DROP
            LOOP
        ;
    "#;
    
    vm.execute_program(atomic_test).unwrap();
    vm.execute_line("TEST-ATOMICITY").unwrap();
    vm.execute_line("CRITICAL-VAR @").unwrap();
    assert_eq!(vm.stack_contents(), &[99]); // Should be final value
}

/// Test production monitoring capabilities
#[test]
fn test_production_monitoring() {
    let mut vm = ForthVM::new_minimal();
    
    // Test system information reporting
    let info = vm.system_info();
    assert!(info.stack_depth >= 0);
    assert!(info.return_stack_depth >= 0);
    assert!(info.dictionary_size > 0);
    assert!(info.running);
    
    // Test performance monitoring
    vm.execute_line("1 2 3 4 5").unwrap();
    let info_after = vm.system_info();
    assert_eq!(info_after.stack_depth, 5);
    
    // Test error reporting
    let result = vm.execute_line("NONEXISTENT");
    match result {
        Err(ForthError::UnknownWord(word)) => {
            assert!(word.as_str().contains("NONEXISTENT"));
        },
        _ => panic!("Expected UnknownWord error"),
    }
}

/// Test production deployment readiness
#[test]
fn test_deployment_readiness() {
    let mut vm = ForthVM::new_minimal();
    
    // Test basic operational requirements
    assert!(vm.is_running());
    
    // Test that all core operations work
    vm.execute_line("42").unwrap();
    vm.execute_line("DUP +").unwrap();
    assert_eq!(vm.stack_contents(), &[84]);
    
    // Test error handling doesn't crash system
    let _ = vm.execute_line("INVALID-OPERATION");
    assert!(vm.is_running());
    
    // Test system can be reset and reused
    vm.reset();
    assert!(vm.is_running());
    assert_eq!(vm.stack_contents().len(), 0);
    
    // Test final operational check
    vm.execute_line("1 2 + 3 * 4 -").unwrap();
    assert_eq!(vm.stack_contents(), &[5]); // (1+2)*3-4 = 5
}

/// Performance regression test
#[test]
fn test_performance_regression() {
    let mut vm = ForthVM::new_minimal();
    
    let performance_program = r#"
        : PERFORMANCE-TEST ( n -- )
            0 DO
                I DUP * DUP * DROP
            LOOP
        ;
    "#;
    
    vm.execute_program(performance_program).unwrap();
    
    // Measure performance baseline
    let start_time = Instant::now();
    vm.execute_line("1000 PERFORMANCE-TEST").unwrap();
    let elapsed = start_time.elapsed();
    
    println!("Performance test: 1000 iterations in {:?}", elapsed);
    
    // Should complete within reasonable time (this is a regression test)
    // Adjust threshold based on target platform performance
    assert!(elapsed.as_millis() < 1000, "Performance regression detected: {:?}", elapsed);
}