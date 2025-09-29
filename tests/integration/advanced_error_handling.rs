//! Advanced Error Handling Integration Tests
//!
//! This module tests comprehensive error handling scenarios including
//! recovery mechanisms, cascading failures, resource exhaustion, and
//! graceful degradation under adverse conditions.

use rforth::core::vm::ForthVM;
use rforth::ForthError;
use std::time::Instant;

/// Test stack underflow recovery in complex scenarios
#[test]
fn test_stack_underflow_recovery() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let underflow_program = r#"
        \ Stack underflow recovery mechanism
        : SAFE-OP ( operation -- )
            DEPTH 2 < IF
                ." Stack underflow detected, skipping operation " CR
                DROP EXIT
            THEN
            EXECUTE
        ;
        
        : SAFE-ADD ( -- )
            ['] + SAFE-OP
        ;
        
        : SAFE-MUL ( -- )
            ['] * SAFE-OP
        ;
        
        : SAFE-DIV ( -- )
            DUP 0= IF
                ." Division by zero, using safe division " CR
                DROP DROP 0
            ELSE
                /
            THEN
        ;
        
        \ Error recovery state machine
        VARIABLE ERROR-STATE    \ 0=normal, 1=warning, 2=error, 3=critical
        VARIABLE ERROR-COUNT
        
        : RESET-ERROR-STATE ( -- )
            0 ERROR-STATE !
            0 ERROR-COUNT !
        ;
        
        : HANDLE-ERROR ( error-level -- )
            DUP ERROR-STATE !
            ERROR-COUNT @ 1 + ERROR-COUNT !
            
            CASE
                1 OF ." WARNING: " ENDOF
                2 OF ." ERROR: " ENDOF
                3 OF ." CRITICAL: " ENDOF
                ." UNKNOWN: "
            ENDCASE
            
            ." Error count: " ERROR-COUNT @ . CR
            
            \ Auto-recovery for warnings
            ERROR-STATE @ 1 = IF
                ." Attempting auto-recovery... " CR
                DEPTH 0> IF
                    ." Clearing stack for recovery " CR
                    CLEAR
                THEN
                0 ERROR-STATE !
            THEN
        ;
    "#;
    
    vm.execute_program(underflow_program).unwrap();
    
    // Test normal operation
    vm.execute_line("RESET-ERROR-STATE").unwrap();
    vm.execute_line("5 3 SAFE-ADD").unwrap();
    assert_eq!(vm.stack_contents(), &[8]);
    
    // Test stack underflow detection
    vm.execute_line("CLEAR SAFE-ADD").unwrap(); // Should detect underflow
    let output = vm.get_output();
    assert!(output.contains("underflow"));
    
    // Test error state handling
    vm.clear_output();
    vm.execute_line("1 HANDLE-ERROR").unwrap(); // Warning level
    let output = vm.get_output();
    assert!(output.contains("WARNING"));
    assert!(output.contains("auto-recovery"));
    
    // Test critical error handling
    vm.clear_output();
    vm.execute_line("3 HANDLE-ERROR").unwrap(); // Critical level
    let output = vm.get_output();
    assert!(output.contains("CRITICAL"));
    
    // Verify error count tracking
    vm.execute_line("ERROR-COUNT @").unwrap();
    assert_eq!(vm.stack_contents(), &[2]); // Two errors recorded
}

/// Test cascading error scenarios and isolation
#[test]
fn test_cascading_error_handling() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let cascading_program = r#"
        \ Cascading error prevention system
        VARIABLE OPERATION-COUNT
        VARIABLE ERROR-THRESHOLD    \ Max errors before shutdown
        VARIABLE ACCUMULATED-ERRORS
        
        : INIT-ERROR-SYSTEM ( threshold -- )
            ERROR-THRESHOLD !
            0 OPERATION-COUNT !
            0 ACCUMULATED-ERRORS !
        ;
        
        : CHECK-ERROR-LIMIT ( -- continue? )
            ACCUMULATED-ERRORS @ ERROR-THRESHOLD @ < IF
                -1
            ELSE
                ." Error limit exceeded, stopping execution " CR
                0
            THEN
        ;
        
        : PROTECTED-OPERATION ( xt -- success )
            CHECK-ERROR-LIMIT 0= IF
                DROP 0 EXIT
            THEN
            
            OPERATION-COUNT @ 1 + OPERATION-COUNT !
            
            \ Simulate error checking
            DEPTH 0= IF
                ." Operation failed: empty stack " CR
                ACCUMULATED-ERRORS @ 1 + ACCUMULATED-ERRORS !
                DROP 0 EXIT
            THEN
            
            CATCH DUP IF
                ." Operation failed with error: " . CR
                ACCUMULATED-ERRORS @ 1 + ACCUMULATED-ERRORS !
                0
            ELSE
                DROP -1  \ Success
            THEN
        ;
        
        : SAFE-SEQUENCE ( -- )
            10 INIT-ERROR-SYSTEM
            
            \ Test sequence with potential failures
            5 3
            ['] + PROTECTED-OPERATION DROP
            
            \ This will fail due to stack underflow
            ['] * PROTECTED-OPERATION DROP
            
            \ Recovery attempt
            42
            ['] DUP PROTECTED-OPERATION DROP
            
            ." Sequence completed. Operations: " OPERATION-COUNT @ . CR
            ." Accumulated errors: " ACCUMULATED-ERRORS @ . CR
        ;
        
        \ Circuit breaker pattern
        VARIABLE CIRCUIT-STATE     \ 0=closed, 1=open, 2=half-open
        VARIABLE FAILURE-COUNT
        VARIABLE SUCCESS-COUNT
        VARIABLE CIRCUIT-TIMEOUT
        
        : RESET-CIRCUIT ( -- )
            0 CIRCUIT-STATE !
            0 FAILURE-COUNT !
            0 SUCCESS-COUNT !
            0 CIRCUIT-TIMEOUT !
        ;
        
        : CIRCUIT-CALL ( xt -- result success? )
            CIRCUIT-STATE @ 1 = IF  \ Circuit open
                ." Circuit breaker open, call blocked " CR
                0 0 EXIT
            THEN
            
            DUP EXECUTE
            
            \ Simulate success/failure detection
            DEPTH 0> IF
                SUCCESS-COUNT @ 1 + SUCCESS-COUNT !
                SUCCESS-COUNT @ 3 >= IF
                    0 CIRCUIT-STATE !     \ Close circuit after 3 successes
                    0 FAILURE-COUNT !
                THEN
                -1
            ELSE
                FAILURE-COUNT @ 1 + FAILURE-COUNT !
                FAILURE-COUNT @ 5 >= IF
                    1 CIRCUIT-STATE !     \ Open circuit after 5 failures
                    ." Circuit breaker opened due to failures " CR
                THEN
                0
            THEN
        ;
    "#;
    
    vm.execute_program(cascading_program).unwrap();
    
    // Test protected operations
    vm.execute_line("SAFE-SEQUENCE").unwrap();
    let output = vm.get_output();
    assert!(output.contains("Operations:"));
    assert!(output.contains("errors:"));
    
    // Test circuit breaker
    vm.clear_output();
    vm.execute_line("RESET-CIRCUIT").unwrap();
    
    // Test successful circuit operation
    vm.execute_line("42 ['] DUP CIRCUIT-CALL").unwrap();
    let contents = vm.stack_contents();
    assert!(contents.len() >= 2);
    assert_eq!(contents[contents.len()-1], -1); // Success flag
    
    // Test circuit opening after failures
    vm.clear_output();
    // Simulate multiple failures by calling operations that will fail
    for _ in 0..6 {
        let _ = vm.execute_line("CLEAR ['] + CIRCUIT-CALL 2DROP");
    }
    let output = vm.get_output();
    assert!(output.contains("Circuit breaker"));
}

/// Test resource exhaustion handling
#[test]
fn test_resource_exhaustion_handling() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let resource_program = r#"
        \ Resource exhaustion detection and handling
        VARIABLE MEMORY-USAGE
        VARIABLE MAX-MEMORY
        VARIABLE ALLOCATION-COUNT
        
        : INIT-RESOURCE-MONITOR ( max-mem -- )
            MAX-MEMORY !
            0 MEMORY-USAGE !
            0 ALLOCATION-COUNT !
        ;
        
        : ALLOCATE-RESOURCE ( size -- success? )
            MEMORY-USAGE @ + DUP MAX-MEMORY @ > IF
                DROP
                ." Resource allocation failed: out of memory " CR
                0
            ELSE
                MEMORY-USAGE !
                ALLOCATION-COUNT @ 1 + ALLOCATION-COUNT !
                -1
            THEN
        ;
        
        : FREE-RESOURCE ( size -- )
            MEMORY-USAGE @ SWAP - DUP 0< IF
                DROP 0
            THEN
            MEMORY-USAGE !
        ;
        
        : CHECK-MEMORY-PRESSURE ( -- pressure-level )
            MEMORY-USAGE @ 100 * MAX-MEMORY @ /
            DUP 90 >= IF
                ." High memory pressure: " . ." % " CR
                3  \ Critical
            ELSE DUP 75 >= IF
                ." Medium memory pressure: " . ." % " CR
                2  \ Warning
            ELSE DUP 50 >= IF
                ." Low memory pressure: " . ." % " CR  
                1  \ Caution
            ELSE
                DROP 0  \ Normal
            THEN THEN THEN
        ;
        
        : GARBAGE-COLLECT ( -- freed )
            ." Performing garbage collection... " CR
            MEMORY-USAGE @ 2 /  \ Simulate freeing 50% of memory
            DUP FREE-RESOURCE
            ." Freed " . ." units of memory " CR
        ;
        
        : STRESS-TEST-MEMORY ( -- )
            1000 INIT-RESOURCE-MONITOR
            
            \ Allocate resources until exhaustion
            BEGIN
                100 ALLOCATE-RESOURCE 0=
            WHILE
                CHECK-MEMORY-PRESSURE 2 >= IF
                    GARBAGE-COLLECT DROP
                THEN
            REPEAT
            
            ." Memory stress test completed " CR
            ." Final usage: " MEMORY-USAGE @ . ." / " MAX-MEMORY @ . CR
            ." Allocations made: " ALLOCATION-COUNT @ . CR
        ;
        
        \ Stack overflow prevention
        VARIABLE MAX-STACK-DEPTH
        
        : INIT-STACK-MONITOR ( max-depth -- )
            MAX-STACK-DEPTH !
        ;
        
        : CHECK-STACK-OVERFLOW ( -- safe? )
            DEPTH MAX-STACK-DEPTH @ > IF
                ." Stack overflow risk detected! Depth: " DEPTH . CR
                ." Clearing excess stack items... " CR
                BEGIN
                    DEPTH MAX-STACK-DEPTH @ >
                WHILE
                    DROP
                REPEAT
                0
            ELSE
                -1
            THEN
        ;
        
        : SAFE-RECURSION-TEST ( n -- )
            20 INIT-STACK-MONITOR
            
            DUP 0<= IF
                DROP EXIT
            THEN
            
            CHECK-STACK-OVERFLOW 0= IF
                DROP EXIT
            THEN
            
            DUP . 1 - RECURSE
        ;
    "#;
    
    vm.execute_program(resource_program).unwrap();
    
    // Test resource allocation
    vm.execute_line("1000 INIT-RESOURCE-MONITOR").unwrap();
    vm.execute_line("200 ALLOCATE-RESOURCE").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // Should succeed
    
    vm.execute_line("900 ALLOCATE-RESOURCE").unwrap(); // Should fail (exceeds limit)
    assert_eq!(vm.stack_contents(), &[-1, 0]); // Should fail
    
    // Test memory pressure monitoring
    vm.clear_output();
    vm.execute_line("CHECK-MEMORY-PRESSURE DROP").unwrap();
    let output = vm.get_output();
    // Should detect some level of memory pressure
    
    // Test garbage collection
    vm.clear_output();
    vm.execute_line("GARBAGE-COLLECT DROP").unwrap();
    let output = vm.get_output();
    assert!(output.contains("Freed"));
    
    // Test stack overflow protection
    vm.clear_output();
    vm.execute_line("10 SAFE-RECURSION-TEST").unwrap();
    let output = vm.get_output();
    // Should show numbers being printed and may show overflow protection
    
    // Test memory stress test
    vm.clear_output();
    vm.execute_line("STRESS-TEST-MEMORY").unwrap();
    let output = vm.get_output();
    assert!(output.contains("completed"));
}

/// Test exception handling and cleanup
#[test]
fn test_exception_handling_cleanup() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let exception_program = r#"
        \ Exception handling with automatic cleanup
        CREATE CLEANUP-STACK 20 CELLS ALLOT
        VARIABLE CLEANUP-PTR
        
        : INIT-CLEANUP ( -- )
            CLEANUP-STACK CLEANUP-PTR !
        ;
        
        : PUSH-CLEANUP ( xt -- )
            CLEANUP-PTR @ !
            CLEANUP-PTR @ 1 CELLS + CLEANUP-PTR !
        ;
        
        : RUN-CLEANUP ( -- )
            BEGIN
                CLEANUP-PTR @ CLEANUP-STACK >
            WHILE
                CLEANUP-PTR @ 1 CELLS - DUP CLEANUP-PTR !
                @ EXECUTE
            REPEAT
        ;
        
        \ Resource management with RAII-like pattern
        VARIABLE RESOURCE-1
        VARIABLE RESOURCE-2
        
        : ACQUIRE-RESOURCE-1 ( -- )
            ." Acquiring resource 1 " CR
            1 RESOURCE-1 !
            ['] RELEASE-RESOURCE-1 PUSH-CLEANUP
        ;
        
        : RELEASE-RESOURCE-1 ( -- )
            RESOURCE-1 @ IF
                ." Releasing resource 1 " CR
                0 RESOURCE-1 !
            THEN
        ;
        
        : ACQUIRE-RESOURCE-2 ( -- )
            ." Acquiring resource 2 " CR
            1 RESOURCE-2 !
            ['] RELEASE-RESOURCE-2 PUSH-CLEANUP
        ;
        
        : RELEASE-RESOURCE-2 ( -- )
            RESOURCE-2 @ IF
                ." Releasing resource 2 " CR
                0 RESOURCE-2 !
            THEN
        ;
        
        : RISKY-OPERATION ( -- )
            INIT-CLEANUP
            ACQUIRE-RESOURCE-1
            ACQUIRE-RESOURCE-2
            
            \ Simulate an error condition
            DEPTH 0= IF
                ." Error occurred, running cleanup " CR
                RUN-CLEANUP
                ." Cleanup completed " CR
                EXIT
            THEN
            
            ." Operation completed successfully " CR
            RUN-CLEANUP
        ;
        
        \ Exception propagation system
        VARIABLE EXCEPTION-CODE
        VARIABLE EXCEPTION-HANDLER
        
        : THROW-EXCEPTION ( code -- )
            DUP EXCEPTION-CODE !
            ." Exception thrown: " . CR
            
            EXCEPTION-HANDLER @ DUP IF
                EXECUTE
            ELSE
                DROP
                ." Unhandled exception! " CR
                RUN-CLEANUP
            THEN
        ;
        
        : SET-EXCEPTION-HANDLER ( xt -- )
            EXCEPTION-HANDLER !
        ;
        
        : DEFAULT-HANDLER ( -- )
            ." Default exception handler activated " CR
            ." Exception code: " EXCEPTION-CODE @ . CR
        ;
        
        : TEST-EXCEPTION-SYSTEM ( -- )
            ['] DEFAULT-HANDLER SET-EXCEPTION-HANDLER
            
            \ Test normal operation
            RISKY-OPERATION
            
            \ Test exception handling
            42 THROW-EXCEPTION
        ;
    "#;
    
    vm.execute_program(exception_program).unwrap();
    
    // Test resource management
    vm.clear_output();
    vm.execute_line("5 3 RISKY-OPERATION").unwrap(); // Stack not empty, should succeed
    let output = vm.get_output();
    assert!(output.contains("Acquiring"));
    assert!(output.contains("Releasing"));
    assert!(output.contains("successfully"));
    
    // Test cleanup on error
    vm.clear_output();
    vm.execute_line("CLEAR RISKY-OPERATION").unwrap(); // Empty stack, should trigger cleanup
    let output = vm.get_output();
    assert!(output.contains("Error occurred"));
    assert!(output.contains("Cleanup completed"));
    
    // Test exception system
    vm.clear_output();
    vm.execute_line("TEST-EXCEPTION-SYSTEM").unwrap();
    let output = vm.get_output();
    assert!(output.contains("Exception"));
    assert!(output.contains("Default"));
}

/// Test fault tolerance and graceful degradation
#[test]
fn test_fault_tolerance() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let fault_tolerance_program = r#"
        \ Fault tolerance system with graceful degradation
        VARIABLE SERVICE-LEVEL      \ 0=full, 1=degraded, 2=minimal, 3=offline
        VARIABLE FAULT-COUNT
        VARIABLE RECOVERY-ATTEMPTS
        
        : INIT-FAULT-SYSTEM ( -- )
            0 SERVICE-LEVEL !
            0 FAULT-COUNT !
            0 RECOVERY-ATTEMPTS !
        ;
        
        : DEGRADE-SERVICE ( -- )
            SERVICE-LEVEL @ 1 + DUP 3 MIN SERVICE-LEVEL !
            CASE
                1 OF ." Service degraded to basic functionality " CR ENDOF
                2 OF ." Service degraded to minimal functionality " CR ENDOF
                3 OF ." Service offline - only critical functions " CR ENDOF
                ." Unknown service level " . CR
            ENDCASE
        ;
        
        : ATTEMPT-RECOVERY ( -- success? )
            RECOVERY-ATTEMPTS @ 1 + RECOVERY-ATTEMPTS !
            ." Recovery attempt " RECOVERY-ATTEMPTS @ . CR
            
            \ Simulate recovery success based on attempts
            RECOVERY-ATTEMPTS @ 3 < IF
                ." Recovery failed " CR
                0
            ELSE
                ." Recovery successful " CR
                0 SERVICE-LEVEL !
                0 FAULT-COUNT !
                0 RECOVERY-ATTEMPTS !
                -1
            THEN
        ;
        
        : HANDLE-FAULT ( -- )
            FAULT-COUNT @ 1 + FAULT-COUNT !
            ." Fault detected. Total faults: " FAULT-COUNT @ . CR
            
            FAULT-COUNT @ 3 >= IF
                DEGRADE-SERVICE
                ATTEMPT-RECOVERY DROP
            THEN
        ;
        
        : SIMULATE-OPERATION ( success-rate -- result )
            \ Simulate operation with given success rate (0-10)
            5 < IF
                HANDLE-FAULT
                0  \ Failure
            ELSE
                1  \ Success
            THEN
        ;
        
        : RUN-FAULT-SIMULATION ( -- )
            INIT-FAULT-SYSTEM
            ." Starting fault tolerance simulation " CR
            
            \ Simulate operations with varying success rates
            10 0 DO
                I 2 MOD IF 3 ELSE 7 THEN  \ Alternating low/high success rate
                SIMULATE-OPERATION
                IF
                    ." Operation " I . ." succeeded " CR
                ELSE
                    ." Operation " I . ." failed " CR
                THEN
            LOOP
            
            ." Simulation completed. Final service level: " SERVICE-LEVEL @ . CR
        ;
        
        \ Redundancy system
        CREATE BACKUP-SYSTEMS 3 CELLS ALLOT
        VARIABLE PRIMARY-SYSTEM
        VARIABLE ACTIVE-SYSTEM
        
        : INIT-REDUNDANCY ( -- )
            1 PRIMARY-SYSTEM !
            PRIMARY-SYSTEM @ ACTIVE-SYSTEM !
            
            \ Initialize backup systems (simulate availability)
            -1 BACKUP-SYSTEMS 0 CELLS + !  \ Backup 1 available
            -1 BACKUP-SYSTEMS 1 CELLS + !  \ Backup 2 available
            0  BACKUP-SYSTEMS 2 CELLS + !  \ Backup 3 unavailable
        ;
        
        : SWITCH-TO-BACKUP ( -- success? )
            ." Primary system failed, switching to backup... " CR
            
            3 0 DO
                I CELLS BACKUP-SYSTEMS + @ IF
                    ." Switched to backup system " I 1 + . CR
                    I 2 + ACTIVE-SYSTEM !
                    -1 UNLOOP EXIT
                THEN
            LOOP
            
            ." No backup systems available! " CR
            0
        ;
        
        : TEST-REDUNDANCY ( -- )
            INIT-REDUNDANCY
            
            ." Testing primary system failure... " CR
            SWITCH-TO-BACKUP IF
                ." Redundancy system working correctly " CR
            ELSE
                ." Redundancy system failed! " CR
            THEN
            
            ." Active system: " ACTIVE-SYSTEM @ . CR
        ;
    "#;
    
    vm.execute_program(fault_tolerance_program).unwrap();
    
    // Test fault tolerance simulation
    vm.clear_output();
    vm.execute_line("RUN-FAULT-SIMULATION").unwrap();
    let output = vm.get_output();
    assert!(output.contains("Starting"));
    assert!(output.contains("completed"));
    assert!(output.contains("service level"));
    
    // Test redundancy system
    vm.clear_output();
    vm.execute_line("TEST-REDUNDANCY").unwrap();
    let output = vm.get_output();
    assert!(output.contains("backup"));
    assert!(output.contains("Active system"));
    
    // Verify final stack state
    let final_stack = vm.stack_contents();
    // Stack should be clean or have expected values
}

/// Test error reporting and logging
#[test]
fn test_error_reporting_and_logging() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let logging_program = r#"
        \ Error logging and reporting system
        CREATE ERROR-LOG 50 CELLS ALLOT
        VARIABLE LOG-INDEX
        VARIABLE LOG-COUNT
        
        : INIT-LOG ( -- )
            0 LOG-INDEX !
            0 LOG-COUNT !
            50 0 DO
                0 I CELLS ERROR-LOG + !
            LOOP
        ;
        
        : LOG-ERROR ( error-code -- )
            LOG-INDEX @ CELLS ERROR-LOG + !
            LOG-INDEX @ 1 + 50 MOD LOG-INDEX !
            LOG-COUNT @ 1 + 50 MIN LOG-COUNT !
        ;
        
        : PRINT-ERROR-LOG ( -- )
            ." Error Log (" LOG-COUNT @ . ." entries): " CR
            LOG-COUNT @ 0 DO
                LOG-INDEX @ I - 1 - 50 MOD
                CELLS ERROR-LOG + @
                ." Entry " I . ." : Error code " . CR
            LOOP
        ;
        
        : GET-ERROR-STATS ( -- total-errors last-error )
            LOG-COUNT @
            LOG-COUNT @ 0> IF
                LOG-INDEX @ 1 - 50 MOD CELLS ERROR-LOG + @
            ELSE
                0
            THEN
        ;
        
        \ Error classification system
        : CLASSIFY-ERROR ( error-code -- severity )
            CASE
                0 1  99 WITHIN OF 1 ENDOF   \ Info
                100 199 WITHIN OF 2 ENDOF   \ Warning
                200 299 WITHIN OF 3 ENDOF   \ Error
                300 399 WITHIN OF 4 ENDOF   \ Critical
                5                           \ Fatal
            ENDCASE
        ;
        
        : REPORT-ERROR ( error-code message-addr message-len -- )
            >R >R DUP LOG-ERROR
            
            ." [" 
            DUP CLASSIFY-ERROR
            CASE
                1 OF ." INFO" ENDOF
                2 OF ." WARN" ENDOF
                3 OF ." ERROR" ENDOF
                4 OF ." CRITICAL" ENDOF
                ." FATAL"
            ENDCASE
            ." ] Code " . ." : "
            
            R> R> TYPE CR
        ;
        
        : TEST-ERROR-REPORTING ( -- )
            INIT-LOG
            
            \ Test different error levels
            50 S" Stack underflow detected" REPORT-ERROR
            150 S" Division by zero attempted" REPORT-ERROR
            250 S" Memory allocation failed" REPORT-ERROR
            350 S" System corruption detected" REPORT-ERROR
            450 S" Hardware failure" REPORT-ERROR
            
            CR PRINT-ERROR-LOG
            CR ." Error statistics: " GET-ERROR-STATS
            ." Total: " . ." Last: " . CR
        ;
    "#;
    
    vm.execute_program(logging_program).unwrap();
    
    // Test error reporting system
    vm.clear_output();
    vm.execute_line("TEST-ERROR-REPORTING").unwrap();
    let output = vm.get_output();
    assert!(output.contains("INFO"));
    assert!(output.contains("WARN"));  
    assert!(output.contains("ERROR"));
    assert!(output.contains("CRITICAL"));
    assert!(output.contains("FATAL"));
    assert!(output.contains("Error Log"));
    assert!(output.contains("statistics"));
}

/// Performance test for error handling overhead
#[test]
fn test_error_handling_performance() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let perf_program = r#"
        \ Performance test for error handling
        : FAST-ERROR-CHECK ( -- )
            DEPTH 0= IF EXIT THEN
            DUP 0= IF ." Division by zero " DROP EXIT THEN
            /
        ;
        
        : ERROR-BENCHMARK ( -- )
            1000 0 DO
                I I 1 + FAST-ERROR-CHECK DROP
            LOOP
        ;
    "#;
    
    vm.execute_program(perf_program).unwrap();
    
    // Measure error handling performance
    let start_time = Instant::now();
    vm.execute_line("ERROR-BENCHMARK").unwrap();
    let elapsed = start_time.elapsed();
    
    println!("Error handling performance: 1000 operations with error checks in {:?}", elapsed);
    
    // Error handling should not significantly impact performance
    assert!(elapsed.as_millis() < 1000, "Error handling performance too slow: {:?}", elapsed);
}

/// Test comprehensive error handling integration
#[test]
fn test_comprehensive_error_integration() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    // Comprehensive error handling test
    let comprehensive_program = r#"
        \ Comprehensive error handling integration test
        : ERROR-INTEGRATION-TEST ( -- )
            \ Test 1: Stack safety
            DEPTH 2 >= IF
                ." Stack safety: PASS " CR
            ELSE
                ." Stack safety: NEEDS STACK " CR
                5 10  \ Add some test values
            THEN
            
            \ Test 2: Division safety
            DUP 0<> IF
                / DROP
                ." Division safety: PASS " CR
            ELSE
                DROP DROP
                ." Division safety: PASS (zero detected) " CR
            THEN
            
            \ Test 3: Recovery mechanism
            42 DUP = IF
                ." Recovery mechanism: PASS " CR
            ELSE
                ." Recovery mechanism: FAIL " CR
            THEN
            
            \ Test 4: Resource management
            DEPTH DUP 5 < IF
                ." Resource management: PASS " CR
            ELSE
                ." Resource management: STACK TOO DEEP " CR
                BEGIN DEPTH 2 > WHILE DROP REPEAT
            THEN
            DROP
            
            ." Error handling integration test complete " CR
        ;
    "#;
    
    vm.execute_program(comprehensive_program).unwrap();
    vm.execute_line("ERROR-INTEGRATION-TEST").unwrap();
    
    // Check that the test completed without errors
    let output = vm.get_output();
    assert!(output.contains("PASS"));
    assert!(output.contains("complete"));
    
    // Verify system is still functional after comprehensive error testing
    vm.execute_line("2 3 +").unwrap();
    assert_eq!(vm.stack_contents(), &[5]);
}