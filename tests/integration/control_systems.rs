//! Control Systems Integration Tests
//!
//! This module tests control system implementations in Forth including
//! PID controllers, state machines, and real-time control algorithms.

use rforth::core::vm::ForthVM;
use rforth::ForthError;
use std::time::Instant;

/// Test PID controller implementation
#[test]
fn test_pid_controller() {
    let mut vm = ForthVM::new_minimal();
    
    let pid_program = r#"
        \ PID Controller implementation
        \ Variables for PID state
        VARIABLE PID-KP        \ Proportional gain
        VARIABLE PID-KI        \ Integral gain  
        VARIABLE PID-KD        \ Derivative gain
        VARIABLE PID-PREV-ERROR
        VARIABLE PID-INTEGRAL
        VARIABLE PID-SETPOINT
        
        : PID-INIT ( kp ki kd setpoint -- )
            PID-SETPOINT !
            PID-KD !
            PID-KI !
            PID-KP !
            0 PID-PREV-ERROR !
            0 PID-INTEGRAL !
        ;
        
        : PID-UPDATE ( process-value dt -- output )
            >R                           \ Save dt
            PID-SETPOINT @ SWAP -        \ Calculate error = setpoint - pv
            
            \ Proportional term
            DUP PID-KP @ *               \ P = Kp * error
            
            \ Integral term  
            DUP R@ * PID-INTEGRAL @ +    \ Integrate error
            DUP PID-INTEGRAL !           \ Update integral
            PID-KI @ *                   \ I = Ki * integral
            
            \ Derivative term
            DUP PID-PREV-ERROR @ -       \ error - prev_error
            R> /                         \ / dt
            PID-KD @ *                   \ D = Kd * derivative
            
            \ Update previous error
            PID-PREV-ERROR !
            
            \ Sum all terms: P + I + D
            + +
        ;
        
        : PID-RESET ( -- )
            0 PID-PREV-ERROR !
            0 PID-INTEGRAL !
        ;
    "#;
    
    vm.execute_program(pid_program).unwrap();
    
    // Initialize PID controller (Kp=2, Ki=1, Kd=1, setpoint=100)
    vm.execute_line("2 1 1 100 PID-INIT").unwrap();
    
    // Test PID response to process value of 80 (error = 20)
    vm.execute_line("80 1 PID-UPDATE").unwrap();
    // Expected: P=40, I=20, D=20, Total=80
    assert_eq!(vm.stack_contents(), &[80]);
    
    // Test another update with process value 90 (error = 10)
    vm.execute_line("90 1 PID-UPDATE").unwrap();
    // Error decreased, so derivative should be negative
    let output = vm.stack_contents()[1];
    assert!(output > 0 && output < 80); // Should be positive but less than previous
}

/// Test state machine implementation
#[test]
fn test_state_machine() {
    let mut vm = ForthVM::new_minimal();
    
    let state_machine_program = r#"
        \ Simple traffic light state machine
        0 CONSTANT STATE-RED
        1 CONSTANT STATE-YELLOW
        2 CONSTANT STATE-GREEN
        
        VARIABLE CURRENT-STATE
        VARIABLE STATE-TIMER
        
        : STATE-INIT ( -- )
            STATE-RED CURRENT-STATE !
            0 STATE-TIMER !
        ;
        
        : STATE-TICK ( -- )
            STATE-TIMER @ 1 + STATE-TIMER !
            CURRENT-STATE @ 
            CASE
                STATE-RED OF
                    STATE-TIMER @ 30 >= IF
                        STATE-GREEN CURRENT-STATE !
                        0 STATE-TIMER !
                    THEN
                ENDOF
                STATE-YELLOW OF
                    STATE-TIMER @ 5 >= IF
                        STATE-RED CURRENT-STATE !
                        0 STATE-TIMER !
                    THEN
                ENDOF
                STATE-GREEN OF
                    STATE-TIMER @ 25 >= IF
                        STATE-YELLOW CURRENT-STATE !
                        0 STATE-TIMER !
                    THEN
                ENDOF
            ENDCASE
        ;
        
        : GET-STATE ( -- state )
            CURRENT-STATE @
        ;
        
        : GET-TIMER ( -- timer )
            STATE-TIMER @
        ;
    "#;
    
    vm.execute_program(state_machine_program).unwrap();
    
    // Initialize state machine
    vm.execute_line("STATE-INIT").unwrap();
    vm.execute_line("GET-STATE").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // Should start in RED state
    
    // Simulate 30 ticks (should transition to GREEN)
    for _ in 0..30 {
        vm.execute_line("STATE-TICK").unwrap();
    }
    
    vm.execute_line("GET-STATE").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 2]); // Should be in GREEN state
    
    // Simulate 25 more ticks (should transition to YELLOW)
    for _ in 0..25 {
        vm.execute_line("STATE-TICK").unwrap();
    }
    
    vm.execute_line("GET-STATE").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 2, 1]); // Should be in YELLOW state
}

/// Test digital filter implementation (moving average)
#[test]
fn test_digital_filter() {
    let mut vm = ForthVM::new_minimal();
    
    let filter_program = r#"
        \ Moving average filter
        VARIABLE FILTER-SIZE
        VARIABLE FILTER-INDEX
        VARIABLE FILTER-SUM
        CREATE FILTER-BUFFER 10 CELLS ALLOT
        
        : FILTER-INIT ( size -- )
            DUP FILTER-SIZE !
            0 DO
                0 I CELLS FILTER-BUFFER + !
            LOOP
            0 FILTER-INDEX !
            0 FILTER-SUM !
        ;
        
        : FILTER-UPDATE ( value -- filtered-value )
            \ Remove old value from sum
            FILTER-INDEX @ CELLS FILTER-BUFFER + @
            FILTER-SUM @ SWAP - FILTER-SUM !
            
            \ Add new value
            DUP FILTER-SUM @ + FILTER-SUM !
            
            \ Store new value in buffer
            FILTER-INDEX @ CELLS FILTER-BUFFER + !
            
            \ Update index (circular)
            FILTER-INDEX @ 1 + FILTER-SIZE @ MOD FILTER-INDEX !
            
            \ Return filtered value (average)
            FILTER-SUM @ FILTER-SIZE @ /
        ;
    "#;
    
    vm.execute_program(filter_program).unwrap();
    
    // Initialize 5-point moving average filter
    vm.execute_line("5 FILTER-INIT").unwrap();
    
    // Test filter with step input
    vm.execute_line("10 FILTER-UPDATE").unwrap();
    assert_eq!(vm.stack_contents(), &[2]); // 10/5 = 2
    
    vm.execute_line("10 FILTER-UPDATE").unwrap();
    assert_eq!(vm.stack_contents(), &[2, 4]); // 20/5 = 4
    
    vm.execute_line("10 FILTER-UPDATE").unwrap();
    assert_eq!(vm.stack_contents(), &[2, 4, 6]); // 30/5 = 6
    
    // After 5 updates with 10, should converge to 10
    vm.execute_line("10 FILTER-UPDATE").unwrap();
    vm.execute_line("10 FILTER-UPDATE").unwrap();
    assert_eq!(vm.stack_contents(), &[2, 4, 6, 8, 10]); // 50/5 = 10
}

/// Test PWM (Pulse Width Modulation) generation
#[test]
fn test_pwm_generator() {
    let mut vm = ForthVM::new_minimal();
    
    let pwm_program = r#"
        \ PWM Generator
        VARIABLE PWM-PERIOD    \ PWM period (total time)
        VARIABLE PWM-DUTY      \ Duty cycle (0-100)
        VARIABLE PWM-COUNTER   \ Current counter value
        
        : PWM-INIT ( period duty -- )
            PWM-DUTY !
            PWM-PERIOD !
            0 PWM-COUNTER !
        ;
        
        : PWM-TICK ( -- output )
            PWM-COUNTER @ 1 + DUP PWM-COUNTER !
            PWM-PERIOD @ >= IF
                0 PWM-COUNTER !
            THEN
            
            \ Calculate duty cycle threshold
            PWM-PERIOD @ PWM-DUTY @ * 100 /
            PWM-COUNTER @ < IF
                1  \ High output
            ELSE
                0  \ Low output
            THEN
        ;
        
        : PWM-SET-DUTY ( duty -- )
            PWM-DUTY !
        ;
    "#;
    
    vm.execute_program(pwm_program).unwrap();
    
    // Initialize PWM with period=10, duty=50%
    vm.execute_line("10 50 PWM-INIT").unwrap();
    
    // Test PWM output over one period
    let mut high_count = 0;
    let mut low_count = 0;
    
    for _ in 0..10 {
        vm.execute_line("PWM-TICK").unwrap();
        let output = vm.stack_contents().last().unwrap();
        if *output == 1 {
            high_count += 1;
        } else {
            low_count += 1;
        }
    }
    
    // Should be approximately 50% duty cycle (5 high, 5 low)
    assert!(high_count >= 4 && high_count <= 6);
    assert!(low_count >= 4 && low_count <= 6);
}

/// Test servo control system
#[test]
fn test_servo_control() {
    let mut vm = ForthVM::new_minimal();
    
    let servo_program = r#"
        \ Servo control system
        VARIABLE SERVO-POSITION    \ Current position
        VARIABLE SERVO-TARGET      \ Target position
        VARIABLE SERVO-MAX-SPEED   \ Maximum speed
        
        : SERVO-INIT ( position max-speed -- )
            SERVO-MAX-SPEED !
            DUP SERVO-POSITION !
            SERVO-TARGET !
        ;
        
        : SERVO-SET-TARGET ( target -- )
            SERVO-TARGET !
        ;
        
        : SERVO-UPDATE ( -- )
            SERVO-TARGET @ SERVO-POSITION @ -  \ Calculate error
            DUP ABS SERVO-MAX-SPEED @ MIN      \ Limit speed
            SWAP 0< IF NEGATE THEN             \ Apply direction
            SERVO-POSITION @ + SERVO-POSITION !
        ;
        
        : SERVO-GET-POSITION ( -- position )
            SERVO-POSITION @
        ;
        
        : SERVO-AT-TARGET? ( -- flag )
            SERVO-TARGET @ SERVO-POSITION @ = 
        ;
    "#;
    
    vm.execute_program(servo_program).unwrap();
    
    // Initialize servo at position 0, max speed 5
    vm.execute_line("0 5 SERVO-INIT").unwrap();
    
    // Set target to 20
    vm.execute_line("20 SERVO-SET-TARGET").unwrap();
    
    // Update servo position (should move towards target)
    vm.execute_line("SERVO-UPDATE").unwrap();
    vm.execute_line("SERVO-GET-POSITION").unwrap();
    assert_eq!(vm.stack_contents(), &[5]); // Should move 5 units
    
    // Continue updating until at target
    for _ in 0..3 {
        vm.execute_line("SERVO-UPDATE").unwrap();
    }
    
    vm.execute_line("SERVO-GET-POSITION").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 20]); // Should reach target
    
    vm.execute_line("SERVO-AT-TARGET?").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 20, -1]); // Should be at target
}

/// Test sensor fusion (simple complementary filter)
#[test]
fn test_sensor_fusion() {
    let mut vm = ForthVM::new_minimal();
    
    let fusion_program = r#"
        \ Complementary filter for sensor fusion
        VARIABLE FUSION-ALPHA      \ Filter coefficient (0-100)
        VARIABLE FUSION-STATE      \ Current fused state
        
        : FUSION-INIT ( alpha initial-state -- )
            FUSION-STATE !
            FUSION-ALPHA !
        ;
        
        : FUSION-UPDATE ( sensor1 sensor2 -- fused )
            \ Complementary filter: fused = alpha * sensor1 + (1-alpha) * sensor2
            FUSION-ALPHA @ *           \ sensor2 * alpha
            100 FUSION-ALPHA @ - *     \ sensor1 * (100 - alpha)
            + 100 /                    \ Sum and normalize
            DUP FUSION-STATE !         \ Update state
        ;
        
        : FUSION-GET-STATE ( -- state )
            FUSION-STATE @
        ;
    "#;
    
    vm.execute_program(fusion_program).unwrap();
    
    // Initialize fusion filter with 70% weight on sensor1
    vm.execute_line("70 0 FUSION-INIT").unwrap();
    
    // Test sensor fusion
    vm.execute_line("100 50 FUSION-UPDATE").unwrap();
    // Expected: (100 * 30 + 50 * 70) / 100 = (3000 + 3500) / 100 = 65
    assert_eq!(vm.stack_contents(), &[65]);
    
    vm.execute_line("80 60 FUSION-UPDATE").unwrap();
    // Expected: (80 * 30 + 60 * 70) / 100 = (2400 + 4200) / 100 = 66
    assert_eq!(vm.stack_contents(), &[65, 66]);
}

/// Test system scheduler implementation
#[test]
fn test_system_scheduler() {
    let mut vm = ForthVM::new_minimal();
    
    let scheduler_program = r#"
        \ Simple task scheduler
        VARIABLE TASK-COUNT
        CREATE TASK-PERIODS 5 CELLS ALLOT    \ Task periods
        CREATE TASK-COUNTERS 5 CELLS ALLOT   \ Task counters
        CREATE TASK-ENABLED 5 CELLS ALLOT    \ Task enable flags
        
        : SCHED-INIT ( -- )
            0 TASK-COUNT !
            5 0 DO
                0 I CELLS TASK-PERIODS + !
                0 I CELLS TASK-COUNTERS + !
                0 I CELLS TASK-ENABLED + !
            LOOP
        ;
        
        : SCHED-ADD-TASK ( period -- task-id )
            TASK-COUNT @ DUP 1 + TASK-COUNT !
            TUCK CELLS TASK-PERIODS + !      \ Store period
            DUP CELLS TASK-COUNTERS + 0 SWAP ! \ Initialize counter
            DUP CELLS TASK-ENABLED + -1 SWAP !  \ Enable task
        ;
        
        : SCHED-DISABLE-TASK ( task-id -- )
            CELLS TASK-ENABLED + 0 SWAP !
        ;
        
        : SCHED-TICK ( -- task-mask )
            0                                \ Initialize task mask
            TASK-COUNT @ 0 DO
                \ Check if task is enabled
                I CELLS TASK-ENABLED + @ IF
                    \ Increment counter
                    I CELLS TASK-COUNTERS + DUP @
                    1 + DUP ROT !
                    
                    \ Check if period reached
                    I CELLS TASK-PERIODS + @
                    >= IF
                        \ Reset counter and set bit in mask
                        0 I CELLS TASK-COUNTERS + !
                        1 I LSHIFT OR
                    THEN
                THEN
            LOOP
        ;
    "#;
    
    vm.execute_program(scheduler_program).unwrap();
    
    // Initialize scheduler
    vm.execute_line("SCHED-INIT").unwrap();
    
    // Add tasks with different periods
    vm.execute_line("5 SCHED-ADD-TASK DROP").unwrap();  // Task 0: period 5
    vm.execute_line("10 SCHED-ADD-TASK DROP").unwrap(); // Task 1: period 10
    vm.execute_line("3 SCHED-ADD-TASK DROP").unwrap();  // Task 2: period 3
    
    // Run scheduler for several ticks
    let mut task0_runs = 0;
    let mut task1_runs = 0;
    let mut task2_runs = 0;
    
    for _ in 0..30 {
        vm.execute_line("SCHED-TICK").unwrap();
        let mask = *vm.stack_contents().last().unwrap();
        
        if mask & 1 != 0 { task0_runs += 1; }
        if mask & 2 != 0 { task1_runs += 1; }
        if mask & 4 != 0 { task2_runs += 1; }
        
        vm.execute_line("DROP").unwrap();
    }
    
    // Task 0 should run 6 times (30/5)
    // Task 1 should run 3 times (30/10)  
    // Task 2 should run 10 times (30/3)
    assert_eq!(task0_runs, 6);
    assert_eq!(task1_runs, 3);
    assert_eq!(task2_runs, 10);
}

/// Test real-time constraints and timing
#[test]
fn test_real_time_constraints() {
    let mut vm = ForthVM::new_minimal();
    
    let timing_program = r#"
        \ Simple timing and deadline checking
        VARIABLE TASK-START-TIME
        VARIABLE TASK-DEADLINE
        VARIABLE CURRENT-TIME
        
        : TIME-INIT ( -- )
            0 CURRENT-TIME !
        ;
        
        : TIME-TICK ( -- )
            CURRENT-TIME @ 1 + CURRENT-TIME !
        ;
        
        : TASK-START ( deadline -- )
            TASK-DEADLINE !
            CURRENT-TIME @ TASK-START-TIME !
        ;
        
        : TASK-CHECK-DEADLINE ( -- flag )
            CURRENT-TIME @ TASK-START-TIME @ -
            TASK-DEADLINE @ <=
        ;
        
        : GET-CURRENT-TIME ( -- time )
            CURRENT-TIME @
        ;
        
        : GET-ELAPSED-TIME ( -- elapsed )
            CURRENT-TIME @ TASK-START-TIME @ -
        ;
    "#;
    
    vm.execute_program(timing_program).unwrap();
    
    // Initialize timing system
    vm.execute_line("TIME-INIT").unwrap();
    
    // Start a task with deadline of 10 time units
    vm.execute_line("10 TASK-START").unwrap();
    
    // Check deadline within time limit
    for _ in 0..5 {
        vm.execute_line("TIME-TICK").unwrap();
    }
    
    vm.execute_line("TASK-CHECK-DEADLINE").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // Should meet deadline
    
    // Continue beyond deadline
    for _ in 0..10 {
        vm.execute_line("TIME-TICK").unwrap();
    }
    
    vm.execute_line("TASK-CHECK-DEADLINE").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0]); // Should miss deadline
}

/// Performance test for control system responsiveness
#[test]
fn test_control_system_performance() {
    let mut vm = ForthVM::new_minimal();
    
    // Load PID controller
    let pid_program = r#"
        VARIABLE PID-KP VARIABLE PID-KI VARIABLE PID-KD
        VARIABLE PID-PREV-ERROR VARIABLE PID-INTEGRAL VARIABLE PID-SETPOINT
        
        : PID-INIT ( kp ki kd setpoint -- )
            PID-SETPOINT ! PID-KD ! PID-KI ! PID-KP !
            0 PID-PREV-ERROR ! 0 PID-INTEGRAL !
        ;
        
        : PID-UPDATE ( process-value dt -- output )
            >R PID-SETPOINT @ SWAP -
            DUP PID-KP @ *
            DUP R@ * PID-INTEGRAL @ + DUP PID-INTEGRAL ! PID-KI @ *
            DUP PID-PREV-ERROR @ - R> / PID-KD @ *
            PID-PREV-ERROR !
            + +
        ;
    "#;
    
    vm.execute_program(pid_program).unwrap();
    vm.execute_line("1 1 1 100 PID-INIT").unwrap();
    
    // Measure time for 1000 PID updates
    let start_time = Instant::now();
    for i in 0..1000 {
        let pv = 50 + (i % 10); // Varying process value
        vm.execute_line(&format!("{} 1 PID-UPDATE DROP", pv)).unwrap();
    }
    let elapsed = start_time.elapsed();
    
    println!("PID performance: 1000 updates in {:?}", elapsed);
    
    // Should complete within reasonable time for real-time applications
    assert!(elapsed.as_millis() < 500, "PID performance too slow: {:?}", elapsed);
}

/// Test fault detection and recovery
#[test]
fn test_fault_detection() {
    let mut vm = ForthVM::new_minimal();
    
    let fault_program = r#"
        \ Fault detection system
        VARIABLE FAULT-THRESHOLD
        VARIABLE FAULT-COUNT
        VARIABLE SYSTEM-STATE     \ 0=normal, 1=warning, 2=fault
        
        : FAULT-INIT ( threshold -- )
            FAULT-THRESHOLD !
            0 FAULT-COUNT !
            0 SYSTEM-STATE !
        ;
        
        : FAULT-CHECK ( sensor-value expected-value -- )
            - ABS                      \ Calculate absolute error
            FAULT-THRESHOLD @ > IF     \ If error exceeds threshold
                FAULT-COUNT @ 1 + FAULT-COUNT !
                FAULT-COUNT @ 3 >= IF  \ 3 consecutive faults
                    2 SYSTEM-STATE !   \ Set fault state
                ELSE
                    1 SYSTEM-STATE !   \ Set warning state
                THEN
            ELSE
                0 FAULT-COUNT !        \ Reset fault counter
                0 SYSTEM-STATE !       \ Normal state
            THEN
        ;
        
        : GET-SYSTEM-STATE ( -- state )
            SYSTEM-STATE @
        ;
        
        : FAULT-RESET ( -- )
            0 FAULT-COUNT !
            0 SYSTEM-STATE !
        ;
    "#;
    
    vm.execute_program(fault_program).unwrap();
    
    // Initialize fault detection with threshold of 10
    vm.execute_line("10 FAULT-INIT").unwrap();
    
    // Test normal operation
    vm.execute_line("100 105 FAULT-CHECK").unwrap(); // Error = 5, within threshold
    vm.execute_line("GET-SYSTEM-STATE").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // Normal state
    
    // Test fault conditions
    vm.execute_line("100 120 FAULT-CHECK").unwrap(); // Error = 20, exceeds threshold
    vm.execute_line("GET-SYSTEM-STATE").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 1]); // Warning state
    
    // Additional faults should trigger fault state
    vm.execute_line("100 125 FAULT-CHECK").unwrap();
    vm.execute_line("100 130 FAULT-CHECK").unwrap();
    vm.execute_line("GET-SYSTEM-STATE").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 1, 2]); // Fault state
    
    // Test recovery
    vm.execute_line("FAULT-RESET").unwrap();
    vm.execute_line("GET-SYSTEM-STATE").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 1, 2, 0]); // Back to normal
}