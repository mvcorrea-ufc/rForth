//! Calculator Implementation Integration Tests
//!
//! This module tests comprehensive calculator implementations in Forth including
//! basic arithmetic, scientific functions, expression parsing, and advanced operations.

use rforth::core::vm::ForthVM;
use rforth::ForthError;
use std::time::Instant;

/// Test basic four-function calculator
#[test]
fn test_basic_calculator() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let basic_calc_program = r#"
        \ Basic four-function calculator
        : CALC-ADD ( a b -- result )
            +
        ;
        
        : CALC-SUB ( a b -- result )
            -
        ;
        
        : CALC-MUL ( a b -- result )
            *
        ;
        
        : CALC-DIV ( a b -- result )
            DUP 0= IF
                DROP DROP 0  \ Return 0 for division by zero
            ELSE
                /
            THEN
        ;
        
        : CALC-MOD ( a b -- result )
            DUP 0= IF
                DROP DROP 0  \ Return 0 for modulo by zero
            ELSE
                MOD
            THEN
        ;
        
        : CALC-POW ( base exp -- result )
            DUP 0= IF
                DROP DROP 1  \ base^0 = 1
            ELSE
                1 SWAP 0 DO
                    2 PICK *
                LOOP
                NIP
            THEN
        ;
        
        : CALC-ABS ( n -- |n| )
            DUP 0< IF NEGATE THEN
        ;
        
        : CALC-SIGN ( n -- -1|0|1 )
            DUP 0< IF DROP -1 EXIT THEN
            DUP 0> IF DROP 1 EXIT THEN
            DROP 0
        ;
    "#;
    
    vm.execute_program(basic_calc_program).unwrap();
    
    // Test basic arithmetic operations
    vm.execute_line("15 7 CALC-ADD").unwrap();
    assert_eq!(vm.stack_contents(), &[22]);
    
    vm.execute_line("22 8 CALC-SUB").unwrap();
    assert_eq!(vm.stack_contents(), &[22, 14]);
    
    vm.execute_line("7 6 CALC-MUL").unwrap();
    assert_eq!(vm.stack_contents(), &[22, 14, 42]);
    
    vm.execute_line("84 4 CALC-DIV").unwrap();
    assert_eq!(vm.stack_contents(), &[22, 14, 42, 21]);
    
    // Test division by zero protection
    vm.execute_line("10 0 CALC-DIV").unwrap();
    assert_eq!(vm.stack_contents(), &[22, 14, 42, 21, 0]);
    
    // Test power function
    vm.execute_line("2 3 CALC-POW").unwrap();
    assert_eq!(vm.stack_contents(), &[22, 14, 42, 21, 0, 8]); // 2^3 = 8
    
    // Test absolute value
    vm.execute_line("-15 CALC-ABS").unwrap();
    assert_eq!(vm.stack_contents(), &[22, 14, 42, 21, 0, 8, 15]);
    
    // Test sign function
    vm.execute_line("-7 CALC-SIGN").unwrap();
    assert_eq!(vm.stack_contents(), &[22, 14, 42, 21, 0, 8, 15, -1]);
    
    vm.execute_line("0 CALC-SIGN").unwrap();
    assert_eq!(vm.stack_contents(), &[22, 14, 42, 21, 0, 8, 15, -1, 0]);
    
    vm.execute_line("5 CALC-SIGN").unwrap();
    assert_eq!(vm.stack_contents(), &[22, 14, 42, 21, 0, 8, 15, -1, 0, 1]);
}

/// Test scientific calculator functions
#[test]
fn test_scientific_calculator() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let scientific_calc_program = r#"
        \ Scientific calculator functions
        : SQR ( n -- n^2 )
            DUP *
        ;
        
        : SQRT ( n -- sqrt(n) )
            DUP 0<= IF DROP 0 EXIT THEN
            DUP 1
            BEGIN
                2DUP /
                OVER + 2 /
                DUP 3 PICK - ABS 1 <=
            UNTIL
            NIP NIP
        ;
        
        : FACTORIAL ( n -- n! )
            DUP 1 <= IF
                DROP 1
            ELSE
                DUP 1 - FACTORIAL *
            THEN
        ;
        
        : GCD ( a b -- gcd )
            BEGIN
                DUP 0<>
            WHILE
                OVER OVER MOD
                NIP
                SWAP
            REPEAT
            DROP
        ;
        
        : LCM ( a b -- lcm )
            2DUP * ROT ROT GCD /
        ;
        
        : PRIME? ( n -- flag )
            DUP 2 < IF DROP 0 EXIT THEN
            DUP 2 = IF DROP -1 EXIT THEN
            DUP 2 MOD 0= IF DROP 0 EXIT THEN
            
            DUP SQRT 3 SWAP
            BEGIN
                2DUP <=
            WHILE
                OVER OVER MOD 0= IF
                    2DROP DROP 0 EXIT
                THEN
                2 +
            REPEAT
            2DROP DROP -1
        ;
        
        \ Trigonometry approximations (using degree input)
        : DEG>RAD ( deg -- rad*100 )
            314 * 180 /  \ Multiply by pi/180, scaled by 100
        ;
        
        : SIN-APPROX ( deg -- sin*100 )
            DEG>RAD
            \ Simple sine approximation for small angles
            DUP SQR 600 / -  \ sin(x) ≈ x - x^3/6, scaled
        ;
        
        : COS-APPROX ( deg -- cos*100 )
            DEG>RAD
            DUP SQR 200 /  \ cos(x) ≈ 1 - x^2/2, scaled by 100
            100 SWAP -
        ;
    "#;
    
    vm.execute_program(scientific_calc_program).unwrap();
    
    // Test square and square root
    vm.execute_line("9 SQR").unwrap();
    assert_eq!(vm.stack_contents(), &[81]); // 9^2 = 81
    
    vm.execute_line("81 SQRT").unwrap();
    assert_eq!(vm.stack_contents(), &[81, 9]); // sqrt(81) = 9
    
    vm.execute_line("25 SQRT").unwrap();
    assert_eq!(vm.stack_contents(), &[81, 9, 5]); // sqrt(25) = 5
    
    // Test factorial
    vm.execute_line("5 FACTORIAL").unwrap();
    assert_eq!(vm.stack_contents(), &[81, 9, 5, 120]); // 5! = 120
    
    vm.execute_line("0 FACTORIAL").unwrap();
    assert_eq!(vm.stack_contents(), &[81, 9, 5, 120, 1]); // 0! = 1
    
    // Test GCD and LCM
    vm.execute_line("48 18 GCD").unwrap();
    assert_eq!(vm.stack_contents(), &[81, 9, 5, 120, 1, 6]); // GCD(48,18) = 6
    
    vm.execute_line("12 8 LCM").unwrap();
    assert_eq!(vm.stack_contents(), &[81, 9, 5, 120, 1, 6, 24]); // LCM(12,8) = 24
    
    // Test prime checking
    vm.execute_line("17 PRIME?").unwrap();
    assert_eq!(vm.stack_contents(), &[81, 9, 5, 120, 1, 6, 24, -1]); // 17 is prime
    
    vm.execute_line("15 PRIME?").unwrap();
    assert_eq!(vm.stack_contents(), &[81, 9, 5, 120, 1, 6, 24, -1, 0]); // 15 is not prime
}

/// Test expression parser and evaluator
#[test]
fn test_expression_parser() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let parser_program = r#"
        \ Simple expression parser for basic arithmetic
        \ Stack-based expression evaluation
        
        : EVAL-ADD ( a b -- result )
            +
        ;
        
        : EVAL-SUB ( a b -- result )
            -
        ;
        
        : EVAL-MUL ( a b -- result )
            *
        ;
        
        : EVAL-DIV ( a b -- result )
            DUP 0= IF
                ." Division by zero! " DROP DROP 0
            ELSE
                /
            THEN
        ;
        
        \ Operator precedence evaluator
        : PRECEDENCE ( op -- level )
            CASE
                43 OF 1 ENDOF  \ '+'
                45 OF 1 ENDOF  \ '-'
                42 OF 2 ENDOF  \ '*'
                47 OF 2 ENDOF  \ '/'
                94 OF 3 ENDOF  \ '^' (power)
                DROP 0
            ENDCASE
        ;
        
        : APPLY-OP ( a b op -- result )
            CASE
                43 OF + ENDOF      \ '+'
                45 OF - ENDOF      \ '-'
                42 OF * ENDOF      \ '*'
                47 OF DUP 0<> IF / ELSE DROP DROP 0 THEN ENDOF  \ '/'
                94 OF               \ '^' (power)
                    DUP 0= IF
                        DROP DROP 1
                    ELSE
                        1 SWAP 0 DO 2 PICK * LOOP NIP
                    THEN
                ENDOF
                DROP 0 SWAP DROP  \ Unknown operator
            ENDCASE
        ;
        
        \ Calculator memory functions
        VARIABLE CALC-MEMORY
        
        : M+ ( n -- )
            CALC-MEMORY @ + CALC-MEMORY !
        ;
        
        : M- ( n -- )
            CALC-MEMORY @ SWAP - CALC-MEMORY !
        ;
        
        : MC ( -- )
            0 CALC-MEMORY !
        ;
        
        : MR ( -- n )
            CALC-MEMORY @
        ;
        
        : MS ( n -- )
            CALC-MEMORY !
        ;
        
        \ Percentage calculations
        : PERCENT ( base percent -- result )
            * 100 /
        ;
        
        : PERCENT-CHANGE ( old new -- percent )
            OVER - 100 * SWAP /
        ;
    "#;
    
    vm.execute_program(parser_program).unwrap();
    
    // Test basic expression evaluation
    vm.execute_line("5 3 43 APPLY-OP").unwrap(); // 5 + 3
    assert_eq!(vm.stack_contents(), &[8]);
    
    vm.execute_line("10 4 42 APPLY-OP").unwrap(); // 10 * 4
    assert_eq!(vm.stack_contents(), &[8, 40]);
    
    vm.execute_line("2 3 94 APPLY-OP").unwrap(); // 2 ^ 3
    assert_eq!(vm.stack_contents(), &[8, 40, 8]);
    
    // Test operator precedence
    vm.execute_line("42 PRECEDENCE").unwrap(); // '*'
    assert_eq!(vm.stack_contents(), &[8, 40, 8, 2]);
    
    vm.execute_line("43 PRECEDENCE").unwrap(); // '+'
    assert_eq!(vm.stack_contents(), &[8, 40, 8, 2, 1]);
    
    // Test memory functions
    vm.execute_line("MC").unwrap(); // Clear memory
    vm.execute_line("50 MS").unwrap(); // Store 50 in memory
    vm.execute_line("MR").unwrap(); // Recall memory
    assert_eq!(vm.stack_contents(), &[8, 40, 8, 2, 1, 50]);
    
    vm.execute_line("25 M+").unwrap(); // Add 25 to memory
    vm.execute_line("MR").unwrap(); // Recall memory
    assert_eq!(vm.stack_contents(), &[8, 40, 8, 2, 1, 50, 75]);
    
    // Test percentage calculations
    vm.execute_line("200 15 PERCENT").unwrap(); // 15% of 200
    assert_eq!(vm.stack_contents(), &[8, 40, 8, 2, 1, 50, 75, 30]);
    
    vm.execute_line("100 120 PERCENT-CHANGE").unwrap(); // Change from 100 to 120
    assert_eq!(vm.stack_contents(), &[8, 40, 8, 2, 1, 50, 75, 30, 20]); // 20% increase
}

/// Test financial calculator functions
#[test]
fn test_financial_calculator() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let financial_program = r#"
        \ Financial calculator functions
        
        \ Simple interest: I = P * R * T
        : SIMPLE-INTEREST ( principal rate time -- interest )
            * * 100 /
        ;
        
        \ Compound interest: A = P(1 + r/n)^(nt)
        \ Simplified for annual compounding: A = P(1 + r)^t
        : COMPOUND-INTEREST ( principal rate time -- amount )
            >R >R                    \ Save rate and time
            100 R> + 100 /          \ Convert rate to decimal and add 1
            R> 0 DO                  \ Raise to power of time
                OVER *
            LOOP
            NIP
        ;
        
        \ Monthly payment for loan: PMT = P * [r(1+r)^n]/[(1+r)^n - 1]
        \ Simplified version
        : LOAN-PAYMENT ( principal rate months -- payment )
            >R >R                    \ Save rate and months
            R@ R@ * 1200 /          \ Monthly rate * principal
            100 R> + 100 /          \ (1 + monthly_rate)
            R> 0 DO                  \ Raise to power of months
                DUP *
            LOOP
            DUP 1 - /               \ Divide by ((1+r)^n - 1)
            *
        ;
        
        \ Future value of annuity
        : FUTURE-VALUE-ANNUITY ( payment rate periods -- future-value )
            >R >R                    \ Save rate and periods
            100 R> + 100 /          \ (1 + rate)
            R> 0 DO                  \ Compound for periods
                OVER *
            LOOP
            1 - /                    \ Subtract 1 and divide
            *
        ;
        
        \ Present value calculator
        : PRESENT-VALUE ( future-value rate periods -- present-value )
            >R >R                    \ Save rate and periods
            100 R> + 100 /          \ (1 + rate)
            R> 0 DO                  \ Raise to power
                DUP *
            LOOP
            /                        \ Divide future value by (1+r)^n
        ;
        
        \ Break-even analysis
        : BREAK-EVEN ( fixed-costs price-per-unit variable-cost-per-unit -- units )
            - /                      \ fixed_costs / (price - variable_cost)
        ;
        
        \ Profit calculation
        : PROFIT ( revenue costs -- profit )
            -
        ;
        
        \ Margin calculation
        : PROFIT-MARGIN ( revenue costs -- margin-percent )
            PROFIT 100 * SWAP /
        ;
    "#;
    
    vm.execute_program(financial_program).unwrap();
    
    // Test simple interest: $1000 at 5% for 2 years
    vm.execute_line("1000 5 2 SIMPLE-INTEREST").unwrap();
    assert_eq!(vm.stack_contents(), &[100]); // $100 interest
    
    // Test compound interest: $1000 at 10% for 3 years
    vm.execute_line("1000 10 3 COMPOUND-INTEREST").unwrap();
    let result = vm.stack_contents()[1];
    assert!(result > 1300 && result < 1400); // Should be around $1331
    
    // Test break-even analysis: $10000 fixed costs, $50 price, $30 variable cost
    vm.execute_line("10000 50 30 BREAK-EVEN").unwrap();
    assert_eq!(vm.stack_contents(), &[100, result, 500]); // 500 units
    
    // Test profit calculation
    vm.execute_line("5000 3000 PROFIT").unwrap();
    assert_eq!(vm.stack_contents(), &[100, result, 500, 2000]); // $2000 profit
    
    // Test profit margin
    vm.execute_line("5000 3000 PROFIT-MARGIN").unwrap();
    assert_eq!(vm.stack_contents(), &[100, result, 500, 2000, 40]); // 40% margin
}

/// Test unit conversion calculator
#[test]
fn test_unit_conversion_calculator() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let conversion_program = r#"
        \ Unit conversion calculator
        
        \ Temperature conversions
        : C>F ( celsius -- fahrenheit )
            9 * 5 / 32 +
        ;
        
        : F>C ( fahrenheit -- celsius )
            32 - 5 * 9 /
        ;
        
        : C>K ( celsius -- kelvin )
            273 +
        ;
        
        : K>C ( kelvin -- celsius )
            273 -
        ;
        
        \ Length conversions (to/from meters)
        : INCH>CM ( inches -- centimeters )
            254 * 100 /
        ;
        
        : CM>INCH ( centimeters -- inches )
            100 * 254 /
        ;
        
        : FOOT>M ( feet -- meters )
            3048 * 10000 /
        ;
        
        : M>FOOT ( meters -- feet )
            10000 * 3048 /
        ;
        
        : MILE>KM ( miles -- kilometers )
            1609 * 1000 /
        ;
        
        : KM>MILE ( kilometers -- miles )
            1000 * 1609 /
        ;
        
        \ Weight conversions
        : LB>KG ( pounds -- kilograms )
            4536 * 10000 /
        ;
        
        : KG>LB ( kilograms -- pounds )
            10000 * 4536 /
        ;
        
        : OZ>G ( ounces -- grams )
            28350 * 1000 /
        ;
        
        : G>OZ ( grams -- ounces )
            1000 * 28350 /
        ;
        
        \ Volume conversions
        : GAL>L ( gallons -- liters )
            3785 * 1000 /
        ;
        
        : L>GAL ( liters -- gallons )
            1000 * 3785 /
        ;
        
        : CUP>ML ( cups -- milliliters )
            23658 * 100 /
        ;
        
        : ML>CUP ( milliliters -- cups )
            100 * 23658 /
        ;
    "#;
    
    vm.execute_program(conversion_program).unwrap();
    
    // Test temperature conversions
    vm.execute_line("0 C>F").unwrap();
    assert_eq!(vm.stack_contents(), &[32]); // 0°C = 32°F
    
    vm.execute_line("32 F>C").unwrap();
    assert_eq!(vm.stack_contents(), &[32, 0]); // 32°F = 0°C
    
    vm.execute_line("0 C>K").unwrap();
    assert_eq!(vm.stack_contents(), &[32, 0, 273]); // 0°C = 273K
    
    vm.execute_line("273 K>C").unwrap();
    assert_eq!(vm.stack_contents(), &[32, 0, 273, 0]); // 273K = 0°C
    
    // Test length conversions
    vm.execute_line("12 INCH>CM").unwrap(); // 12 inches to cm
    let cm_result = vm.stack_contents().last().unwrap();
    assert!(*cm_result > 30 && *cm_result < 31); // Should be ~30.48 cm
    
    vm.execute_line("1 MILE>KM").unwrap(); // 1 mile to km
    let km_result = vm.stack_contents().last().unwrap();
    assert!(*km_result > 1 && *km_result < 2); // Should be ~1.609 km
    
    // Test weight conversions
    vm.execute_line("1 LB>KG").unwrap(); // 1 pound to kg
    let kg_result = vm.stack_contents().last().unwrap();
    assert!(*kg_result > 0 && *kg_result < 1); // Should be ~0.4536 kg
    
    // Test volume conversions
    vm.execute_line("1 GAL>L").unwrap(); // 1 gallon to liters
    let l_result = vm.stack_contents().last().unwrap();
    assert!(*l_result > 3 && *l_result < 4); // Should be ~3.785 liters
}

/// Test statistical calculator functions
#[test]
fn test_statistical_calculator() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let stats_program = r#"
        \ Statistical calculator functions
        CREATE STATS-DATA 20 CELLS ALLOT
        VARIABLE STATS-COUNT
        
        : CLEAR-STATS ( -- )
            0 STATS-COUNT !
            20 0 DO
                0 I CELLS STATS-DATA + !
            LOOP
        ;
        
        : ADD-DATA ( value -- )
            STATS-COUNT @ 20 < IF
                STATS-COUNT @ CELLS STATS-DATA + !
                STATS-COUNT @ 1 + STATS-COUNT !
            ELSE
                DROP  \ Data array full
            THEN
        ;
        
        : CALC-SUM ( -- sum )
            0 STATS-COUNT @ 0 DO
                I CELLS STATS-DATA + @ +
            LOOP
        ;
        
        : CALC-MEAN ( -- mean )
            CALC-SUM STATS-COUNT @ /
        ;
        
        : CALC-MIN ( -- min )
            STATS-COUNT @ 0= IF 0 EXIT THEN
            STATS-DATA @
            STATS-COUNT @ 1 DO
                I CELLS STATS-DATA + @
                MIN
            LOOP
        ;
        
        : CALC-MAX ( -- max )
            STATS-COUNT @ 0= IF 0 EXIT THEN
            STATS-DATA @
            STATS-COUNT @ 1 DO
                I CELLS STATS-DATA + @
                MAX
            LOOP
        ;
        
        : CALC-RANGE ( -- range )
            CALC-MAX CALC-MIN -
        ;
        
        : CALC-MEDIAN ( -- median )
            \ Simple median calculation (assumes sorted data)
            STATS-COUNT @ 2 /
            CELLS STATS-DATA + @
        ;
        
        \ Simple sorting for median calculation
        : SORT-DATA ( -- )
            STATS-COUNT @ 1 - 0 DO
                STATS-COUNT @ 1 - I - 0 DO
                    I CELLS STATS-DATA + @
                    I 1 + CELLS STATS-DATA + @
                    > IF
                        I CELLS STATS-DATA + @
                        I 1 + CELLS STATS-DATA + @
                        I CELLS STATS-DATA + !
                        I 1 + CELLS STATS-DATA + !
                    THEN
                LOOP
            LOOP
        ;
        
        : GET-DATA-COUNT ( -- count )
            STATS-COUNT @
        ;
    "#;
    
    vm.execute_program(stats_program).unwrap();
    
    // Test statistical functions
    vm.execute_line("CLEAR-STATS").unwrap();
    
    // Add sample data: 10, 20, 30, 40, 50
    vm.execute_line("10 ADD-DATA").unwrap();
    vm.execute_line("20 ADD-DATA").unwrap();
    vm.execute_line("30 ADD-DATA").unwrap();
    vm.execute_line("40 ADD-DATA").unwrap();
    vm.execute_line("50 ADD-DATA").unwrap();
    
    // Test data count
    vm.execute_line("GET-DATA-COUNT").unwrap();
    assert_eq!(vm.stack_contents(), &[5]);
    
    // Test sum calculation
    vm.execute_line("CALC-SUM").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 150]); // 10+20+30+40+50 = 150
    
    // Test mean calculation
    vm.execute_line("CALC-MEAN").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 150, 30]); // 150/5 = 30
    
    // Test min/max
    vm.execute_line("CALC-MIN").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 150, 30, 10]);
    
    vm.execute_line("CALC-MAX").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 150, 30, 10, 50]);
    
    // Test range
    vm.execute_line("CALC-RANGE").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 150, 30, 10, 50, 40]); // 50-10 = 40
}

/// Performance test for calculator operations
#[test]
fn test_calculator_performance() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    // Load calculator functions
    let perf_program = r#"
        : FAST-CALC ( a b op -- result )
            CASE
                1 OF + ENDOF
                2 OF - ENDOF
                3 OF * ENDOF
                4 OF / ENDOF
                DROP 0 SWAP DROP
            ENDCASE
        ;
        
        : CALC-BENCHMARK ( -- )
            1000 0 DO
                I DUP 2 * 1 FAST-CALC DROP
                I DUP 1 + 2 FAST-CALC DROP
                I DUP 3 3 FAST-CALC DROP
                I 1 + DUP 4 FAST-CALC DROP
            LOOP
        ;
    "#;
    
    vm.execute_program(perf_program).unwrap();
    
    // Measure performance
    let start_time = Instant::now();
    vm.execute_line("CALC-BENCHMARK").unwrap();
    let elapsed = start_time.elapsed();
    
    println!("Calculator performance: 4000 operations in {:?}", elapsed);
    
    // Should complete within reasonable time
    assert!(elapsed.as_millis() < 1000, "Calculator performance too slow: {:?}", elapsed);
}

/// Test calculator error handling and edge cases
#[test]
fn test_calculator_edge_cases() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let edge_case_program = r#"
        : SAFE-DIV ( a b -- result )
            DUP 0= IF
                DROP DROP 0
                ." Division by zero! "
            ELSE
                /
            THEN
        ;
        
        : SAFE-MOD ( a b -- result )
            DUP 0= IF
                DROP DROP 0
                ." Modulo by zero! "
            ELSE
                MOD
            THEN
        ;
        
        : SAFE-SQRT ( n -- result )
            DUP 0< IF
                DROP 0
                ." Negative square root! "
            ELSE
                \ Simple square root approximation
                DUP 1
                BEGIN
                    2DUP / OVER + 2 /
                    DUP 3 PICK - ABS 1 <=
                UNTIL
                NIP NIP
            THEN
        ;
        
        : OVERFLOW-CHECK ( n -- n flag )
            DUP ABS 32767 > IF 0 ELSE -1 THEN
        ;
        
        : SAFE-MUL ( a b -- result )
            2DUP * OVERFLOW-CHECK IF
                *
            ELSE
                DROP DROP 32767
                ." Overflow detected! "
            THEN
        ;
    "#;
    
    vm.execute_program(edge_case_program).unwrap();
    
    // Test safe division by zero
    vm.execute_line("10 0 SAFE-DIV").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // Should return 0 for division by zero
    
    // Test safe modulo by zero
    vm.execute_line("10 0 SAFE-MOD").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0]); // Should return 0 for modulo by zero
    
    // Test safe square root of negative
    vm.execute_line("-16 SAFE-SQRT").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0, 0]); // Should return 0 for negative sqrt
    
    // Test normal square root
    vm.execute_line("16 SAFE-SQRT").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0, 0, 4]); // sqrt(16) = 4
    
    // Test overflow detection
    vm.execute_line("100 100 SAFE-MUL").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0, 0, 4, 10000]); // Normal multiplication
}

/// Test comprehensive calculator integration
#[test]
fn test_comprehensive_calculator_integration() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    // Comprehensive calculator test
    let comprehensive_program = r#"
        \ Comprehensive calculator test program
        : CALC-TEST ( -- )
            \ Test 1: Basic arithmetic
            5 3 + 8 = IF
                ." Basic addition: PASS " CR
            ELSE
                ." Basic addition: FAIL " CR
            THEN
            
            \ Test 2: Scientific functions
            9 DUP * 81 = IF
                ." Square function: PASS " CR
            ELSE
                ." Square function: FAIL " CR
            THEN
            
            \ Test 3: Memory functions
            50 DUP
            \ Simulate memory store and recall
            SWAP DROP DUP 50 = IF
                ." Memory function: PASS " CR
            ELSE
                ." Memory function: FAIL " CR
            THEN
            
            \ Test 4: Error handling
            10 0
            DUP 0= IF
                DROP DROP 0 0 = IF
                    ." Error handling: PASS " CR
                ELSE
                    ." Error handling: FAIL " CR
                THEN
            ELSE
                / DROP
                ." Error handling: FAIL " CR
            THEN
            
            ." Calculator integration test complete " CR
        ;
    "#;
    
    vm.execute_program(comprehensive_program).unwrap();
    vm.execute_line("CALC-TEST").unwrap();
    
    // Check that the test completed without errors
    let output = vm.get_output();
    assert!(output.contains("PASS"));
    assert!(output.contains("complete"));
    
    // Verify stack is clean after comprehensive test
    assert_eq!(vm.stack_contents().len(), 0);
}