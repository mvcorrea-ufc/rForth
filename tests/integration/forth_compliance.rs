//! Forth 2012 Standard Compliance Tests
//!
//! This module validates compliance with the Forth 2012 standard,
//! testing core word sets and language requirements.

use rforth::core::vm::ForthVM;
use rforth::ForthError;

/// Test Core Word Set - Stack Manipulation
#[test]
fn test_core_stack_manipulation() {
    let mut vm = ForthVM::new_minimal();
    
    // Test DUP ( x -- x x )
    vm.execute_line("42 DUP").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 42]);
    
    // Test DROP ( x -- )
    vm.execute_line("DROP").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
    
    // Test SWAP ( x y -- y x )
    vm.execute_line("17 SWAP").unwrap();
    assert_eq!(vm.stack_contents(), &[17, 42]);
    
    // Test ROT ( x y z -- y z x )
    vm.execute_line("99 ROT").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 99, 17]);
    
    // Test OVER ( x y -- x y x )
    vm.execute_line("OVER").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 99, 17, 99]);
    
    // Test 2DUP ( x y -- x y x y )
    vm.reset();
    vm.execute_line("10 20 2DUP").unwrap();
    assert_eq!(vm.stack_contents(), &[10, 20, 10, 20]);
    
    // Test 2DROP ( x y -- )
    vm.execute_line("2DROP").unwrap();
    assert_eq!(vm.stack_contents(), &[10, 20]);
    
    // Test NIP ( x y -- y )
    vm.execute_line("NIP").unwrap();
    assert_eq!(vm.stack_contents(), &[20]);
    
    // Test TUCK ( x y -- y x y )
    vm.execute_line("30 TUCK").unwrap();
    assert_eq!(vm.stack_contents(), &[30, 20, 30]);
}

/// Test Core Word Set - Arithmetic Operations
#[test]
fn test_core_arithmetic() {
    let mut vm = ForthVM::new_minimal();
    
    // Test basic arithmetic: + - * /
    vm.execute_line("10 5 +").unwrap();
    assert_eq!(vm.stack_contents(), &[15]);
    
    vm.execute_line("20 -").unwrap();
    assert_eq!(vm.stack_contents(), &[-5]);
    
    vm.execute_line("ABS 3 *").unwrap();
    assert_eq!(vm.stack_contents(), &[15]);
    
    vm.execute_line("3 /").unwrap();
    assert_eq!(vm.stack_contents(), &[5]);
    
    // Test modulo and division
    vm.execute_line("17 5 MOD").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 2]);
    
    vm.execute_line("DROP 17 5 /MOD").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 2, 3]); // quotient and remainder
    
    // Test 1+ and 1-
    vm.execute_line("2DROP 10 1+").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 11]);
    
    vm.execute_line("1-").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 10]);
    
    // Test NEGATE and ABS
    vm.execute_line("NEGATE").unwrap();
    assert_eq!(vm.stack_contents(), &[5, -10]);
    
    vm.execute_line("ABS").unwrap();
    assert_eq!(vm.stack_contents(), &[5, 10]);
    
    // Test MIN and MAX
    vm.execute_line("15 MIN").unwrap();
    assert_eq!(vm.stack_contents(), &[5]);
    
    vm.execute_line("15 MAX").unwrap();
    assert_eq!(vm.stack_contents(), &[15]);
}

/// Test Core Word Set - Comparison Operations
#[test]
fn test_core_comparison() {
    let mut vm = ForthVM::new_minimal();
    
    // Test equality comparisons
    vm.execute_line("5 5 =").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
    
    vm.execute_line("DROP 5 3 =").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // false
    
    // Test inequality comparisons
    vm.execute_line("DROP 3 5 <").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
    
    vm.execute_line("DROP 5 3 <").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // false
    
    vm.execute_line("DROP 5 3 >").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
    
    // Test zero comparisons
    vm.execute_line("DROP 0 0=").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
    
    vm.execute_line("DROP 5 0=").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // false
    
    vm.execute_line("DROP -5 0<").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
    
    vm.execute_line("DROP 5 0>").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // true
    
    // Test WITHIN (lower upper n -- flag)
    vm.execute_line("DROP 5 10 7 WITHIN").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // 7 is within [5,10)
    
    vm.execute_line("DROP 5 10 3 WITHIN").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // 3 is not within [5,10)
}

/// Test Core Word Set - Logical Operations
#[test]
fn test_core_logical() {
    let mut vm = ForthVM::new_minimal();
    
    // Test bitwise operations
    vm.execute_line("0xFF 0xF0 AND").unwrap();
    assert_eq!(vm.stack_contents(), &[0xF0]);
    
    vm.execute_line("DROP 0x0F 0xF0 OR").unwrap();
    assert_eq!(vm.stack_contents(), &[0xFF]);
    
    vm.execute_line("DROP 0xFF 0xAA XOR").unwrap();
    assert_eq!(vm.stack_contents(), &[0x55]);
    
    vm.execute_line("DROP 0xFF INVERT").unwrap();
    // INVERT should flip all bits
    assert_eq!(vm.stack_contents(), &[!0xFF]);
    
    // Test logical shift operations
    vm.execute_line("DROP 1 3 LSHIFT").unwrap();
    assert_eq!(vm.stack_contents(), &[8]); // 1 << 3 = 8
    
    vm.execute_line("2 RSHIFT").unwrap();
    assert_eq!(vm.stack_contents(), &[2]); // 8 >> 2 = 2
}

/// Test Core Word Set - Control Structures
#[test]
fn test_core_control_structures() {
    let mut vm = ForthVM::new_minimal();
    
    // Test IF...THEN
    let if_program = r#"
        : TEST-IF ( flag -- result )
            IF 42 ELSE 0 THEN
        ;
    "#;
    vm.execute_program(if_program).unwrap();
    
    vm.execute_line("-1 TEST-IF").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
    
    vm.execute_line("0 TEST-IF").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 0]);
    
    // Test DO...LOOP
    let loop_program = r#"
        : TEST-LOOP ( -- sum )
            0 10 0 DO I + LOOP
        ;
    "#;
    vm.execute_program(loop_program).unwrap();
    
    vm.execute_line("TEST-LOOP").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 0, 45]); // Sum of 0..9 = 45
    
    // Test BEGIN...WHILE...REPEAT
    let while_program = r#"
        : TEST-WHILE ( n -- factorial )
            1 SWAP
            BEGIN
                DUP 0>
            WHILE
                OVER OVER *
                NIP
                SWAP 1 - SWAP
            REPEAT
            DROP
        ;
    "#;
    vm.execute_program(while_program).unwrap();
    
    vm.execute_line("5 TEST-WHILE").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 0, 45, 120]); // 5! = 120
    
    // Test BEGIN...UNTIL
    let until_program = r#"
        : TEST-UNTIL ( -- count )
            0
            BEGIN
                1 +
                DUP 10 =
            UNTIL
        ;
    "#;
    vm.execute_program(until_program).unwrap();
    
    vm.execute_line("TEST-UNTIL").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 0, 45, 120, 10]);
}

/// Test Core Word Set - Memory Operations
#[test]
fn test_core_memory() {
    let mut vm = ForthVM::new_minimal();
    
    // Test variables and memory access
    let memory_program = r#"
        VARIABLE MY-VAR
        
        : TEST-MEMORY ( -- )
            42 MY-VAR !
            MY-VAR @
        ;
    "#;
    vm.execute_program(memory_program).unwrap();
    
    vm.execute_line("TEST-MEMORY").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
    
    // Test constants
    let constant_program = r#"
        42 CONSTANT MY-CONST
        
        : TEST-CONSTANT ( -- n )
            MY-CONST
        ;
    "#;
    vm.execute_program(constant_program).unwrap();
    
    vm.execute_line("TEST-CONSTANT").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 42]);
    
    // Test CREATE...ALLOT
    let allot_program = r#"
        CREATE MY-ARRAY 10 CELLS ALLOT
        
        : TEST-ALLOT ( -- )
            42 MY-ARRAY !
            MY-ARRAY @
        ;
    "#;
    vm.execute_program(allot_program).unwrap();
    
    vm.execute_line("TEST-ALLOT").unwrap();
    assert_eq!(vm.stack_contents(), &[42, 42, 42]);
}

/// Test Core Word Set - I/O Operations
#[test]
fn test_core_io() {
    let mut vm = ForthVM::new_minimal();
    
    // Test numeric output
    vm.execute_line("42 .").unwrap();
    let output = vm.get_output();
    assert!(output.contains("42"));
    vm.clear_output();
    
    // Test character output
    vm.execute_line("65 EMIT").unwrap(); // ASCII 'A'
    let output = vm.get_output();
    assert!(output.contains("A"));
    vm.clear_output();
    
    // Test string output
    let string_program = r#"
        : TEST-STRING ( -- )
            ." Hello, World!"
        ;
    "#;
    vm.execute_program(string_program).unwrap();
    vm.execute_line("TEST-STRING").unwrap();
    let output = vm.get_output();
    assert!(output.contains("Hello, World!"));
}

/// Test Core Word Set - Word Definition
#[test]
fn test_core_word_definition() {
    let mut vm = ForthVM::new_minimal();
    
    // Test simple word definition
    let definition_program = r#"
        : SQUARE ( n -- n^2 )
            DUP *
        ;
        
        : CUBE ( n -- n^3 )
            DUP SQUARE *
        ;
    "#;
    vm.execute_program(definition_program).unwrap();
    
    vm.execute_line("5 SQUARE").unwrap();
    assert_eq!(vm.stack_contents(), &[25]);
    
    vm.execute_line("3 CUBE").unwrap();
    assert_eq!(vm.stack_contents(), &[25, 27]);
    
    // Test recursive definition
    let recursive_program = r#"
        : FACTORIAL ( n -- n! )
            DUP 1 <= IF DROP 1 EXIT THEN
            DUP 1 - FACTORIAL *
        ;
    "#;
    vm.execute_program(recursive_program).unwrap();
    
    vm.execute_line("5 FACTORIAL").unwrap();
    assert_eq!(vm.stack_contents(), &[25, 27, 120]);
}

/// Test Extended Word Set - Double Number Operations
#[test]
fn test_double_number_operations() {
    let mut vm = ForthVM::new_minimal();
    
    // Test double number stack operations
    vm.execute_line("12345 67890 2DUP").unwrap();
    assert_eq!(vm.stack_contents(), &[12345, 67890, 12345, 67890]);
    
    vm.execute_line("2DROP").unwrap();
    assert_eq!(vm.stack_contents(), &[12345, 67890]);
    
    vm.execute_line("2SWAP 11111 22222 2SWAP").unwrap();
    assert_eq!(vm.stack_contents(), &[11111, 22222, 12345, 67890]);
    
    // Test double number arithmetic (if supported)
    vm.execute_line("2DROP 2DROP").unwrap();
    vm.execute_line("1000000 2000000 D+").unwrap();
    assert_eq!(vm.stack_contents(), &[3000000]); // Simple addition for single-cell result
}

/// Test Case Sensitivity and Word Recognition
#[test]
fn test_case_sensitivity() {
    let mut vm = ForthVM::new_minimal();
    
    // Forth is typically case-insensitive for standard words
    vm.execute_line("5 dup").unwrap(); // lowercase
    assert_eq!(vm.stack_contents(), &[5, 5]);
    
    vm.execute_line("DUP").unwrap(); // uppercase
    assert_eq!(vm.stack_contents(), &[5, 5, 5]);
    
    vm.execute_line("Dup").unwrap(); // mixed case
    assert_eq!(vm.stack_contents(), &[5, 5, 5, 5]);
}

/// Test Number Base Conversion
#[test]
fn test_number_base() {
    let mut vm = ForthVM::new_minimal();
    
    // Test different number bases
    vm.execute_line("DECIMAL 255").unwrap();
    assert_eq!(vm.stack_contents(), &[255]);
    
    vm.execute_line("HEX FF").unwrap();
    assert_eq!(vm.stack_contents(), &[255, 255]);
    
    vm.execute_line("DECIMAL").unwrap(); // Switch back to decimal
    
    // Test BASE variable manipulation
    let base_program = r#"
        BASE @ DECIMAL 16 BASE ! FF SWAP BASE !
    "#;
    vm.execute_program(base_program).unwrap();
    assert_eq!(vm.stack_contents(), &[255, 255, 255]);
}

/// Test String Handling
#[test]
fn test_string_handling() {
    let mut vm = ForthVM::new_minimal();
    
    let string_program = r#"
        : TEST-STRING ( -- addr len )
            S" Hello, Forth!"
        ;
        
        : COUNT-CHARS ( addr len -- count )
            0 -ROT
            0 DO
                OVER I + C@ DROP
                1 +
            LOOP
            NIP
        ;
    "#;
    vm.execute_program(string_program).unwrap();
    
    vm.execute_line("TEST-STRING COUNT-CHARS").unwrap();
    assert_eq!(vm.stack_contents(), &[13]); // Length of "Hello, Forth!"
}

/// Test Error Conditions and Exception Handling
#[test]
fn test_error_conditions() {
    let mut vm = ForthVM::new_minimal();
    
    // Test stack underflow
    vm.reset();
    let result = vm.execute_line("+");
    assert!(matches!(result, Err(ForthError::StackUnderflow)));
    
    // Test division by zero
    vm.reset();
    vm.execute_line("5 0").unwrap();
    let result = vm.execute_line("/");
    assert!(matches!(result, Err(ForthError::DivisionByZero)));
    
    // Test unknown word
    vm.reset();
    let result = vm.execute_line("NONEXISTENT-WORD");
    assert!(matches!(result, Err(ForthError::UnknownWord(_))));
    
    // Test successful error recovery
    vm.reset();
    vm.execute_line("42").unwrap();
    assert_eq!(vm.stack_contents(), &[42]);
}

/// Test Dictionary Management
#[test]
fn test_dictionary_management() {
    let mut vm = ForthVM::new_minimal();
    
    // Test word existence checking
    let dict_program = r#"
        : WORD-EXISTS? ( addr len -- flag )
            2DUP FIND NIP NIP 0<>
        ;
        
        : TEST-FIND ( -- )
            S" DUP" WORD-EXISTS?
            S" NONEXISTENT" WORD-EXISTS?
        ;
    "#;
    
    vm.execute_program(dict_program).unwrap();
    vm.execute_line("TEST-FIND").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0]); // DUP exists, NONEXISTENT doesn't
}

/// Test Forth 2012 Compliance - Core Requirements
#[test]
fn test_forth2012_core_requirements() {
    let mut vm = ForthVM::new_minimal();
    
    // Test that all required core words are available
    let core_words = [
        "!", "@", "+", "-", "*", "/", "MOD", "/MOD",
        "=", "<", ">", "0=", "0<", "0>",
        "AND", "OR", "XOR", "INVERT",
        "DUP", "DROP", "SWAP", "ROT", "OVER",
        "IF", "ELSE", "THEN", "DO", "LOOP", "BEGIN", "WHILE", "REPEAT", "UNTIL",
        ":", ";", "VARIABLE", "CONSTANT", "CREATE", "ALLOT",
        ".", "EMIT", "CR", "SPACE", "SPACES",
        "DEPTH", "CLEAR"
    ];
    
    for word in &core_words {
        // Test that word doesn't cause unknown word error
        let test_program = format!(": TEST-{} {} ; FORGET TEST-{}", word, word, word);
        match vm.execute_program(&test_program) {
            Ok(_) => {}, // Word exists and compiled successfully
            Err(ForthError::UnknownWord(_)) => {
                panic!("Required core word '{}' not found", word);
            },
            Err(_) => {
                // Other errors are acceptable (e.g., wrong number of stack items)
                // as we're just testing word existence
            }
        }
    }
}

/// Test Stack Depth Requirements
#[test]
fn test_stack_depth_requirements() {
    let mut vm = ForthVM::new_minimal();
    
    // Forth 2012 requires minimum stack depth
    // Test that we can use at least 48 cells on data stack
    for i in 0..48 {
        vm.execute_line(&i.to_string()).unwrap();
    }
    
    assert_eq!(vm.stack_contents().len(), 48);
    
    // Test that DEPTH returns correct value
    vm.execute_line("DEPTH").unwrap();
    assert_eq!(vm.stack_contents()[48], 48);
}

/// Test Forth 2012 Character Set Requirements
#[test]
fn test_character_set() {
    let mut vm = ForthVM::new_minimal();
    
    // Test that all printable ASCII characters are handled
    for ascii in 32..127 {
        vm.execute_line(&format!("{} EMIT", ascii)).unwrap();
    }
    
    let output = vm.get_output();
    assert!(output.len() >= 95); // Should have output for all printable ASCII
}

/// Test Standard Forth Word Behavior Consistency
#[test]
fn test_word_behavior_consistency() {
    let mut vm = ForthVM::new_minimal();
    
    // Test that TRUE is -1 and FALSE is 0
    vm.execute_line("5 5 =").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // TRUE
    
    vm.execute_line("DROP 5 3 =").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // FALSE
    
    // Test that cell size is consistent
    vm.execute_line("1 CELLS").unwrap();
    let cell_size = vm.stack_contents()[0];
    assert!(cell_size >= 1 && cell_size <= 8); // Reasonable cell size
    
    // Test address arithmetic consistency
    vm.execute_line("DROP HERE DUP 1 CELLS + SWAP -").unwrap();
    assert_eq!(vm.stack_contents(), &[cell_size]);
}