//! Text Processing Integration Tests
//!
//! This module tests text processing capabilities in Forth including
//! string manipulation, parsing, formatting, and text analysis algorithms.

use rforth::core::vm::ForthVM;
use rforth::ForthError;
use std::time::Instant;

/// Test basic string operations and character manipulation
#[test]
fn test_basic_string_operations() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let string_program = r#"
        \ Basic string and character operations
        : CHAR-CODE ( char -- ascii )
            \ For simplicity, we'll work with ASCII values directly
        ;
        
        : IS-DIGIT? ( ascii -- flag )
            DUP 48 >= SWAP 57 <= AND
        ;
        
        : IS-ALPHA? ( ascii -- flag )
            DUP DUP 65 >= SWAP 90 <= AND
            OVER DUP 97 >= SWAP 122 <= AND OR
            NIP
        ;
        
        : TO-UPPER ( ascii -- upper-ascii )
            DUP 97 >= OVER 122 <= AND IF
                32 -
            THEN
        ;
        
        : TO-LOWER ( ascii -- lower-ascii )
            DUP 65 >= OVER 90 <= AND IF
                32 +
            THEN
        ;
    "#;
    
    vm.execute_program(string_program).unwrap();
    
    // Test digit checking
    vm.execute_line("49 IS-DIGIT?").unwrap(); // '1' -> true
    assert_eq!(vm.stack_contents(), &[-1]);
    
    vm.execute_line("65 IS-DIGIT?").unwrap(); // 'A' -> false
    assert_eq!(vm.stack_contents(), &[-1, 0]);
    
    // Test alpha checking
    vm.execute_line("65 IS-ALPHA?").unwrap(); // 'A' -> true
    assert_eq!(vm.stack_contents(), &[-1, 0, -1]);
    
    vm.execute_line("49 IS-ALPHA?").unwrap(); // '1' -> false
    assert_eq!(vm.stack_contents(), &[-1, 0, -1, 0]);
    
    // Test case conversion
    vm.execute_line("97 TO-UPPER").unwrap(); // 'a' -> 'A' (65)
    assert_eq!(vm.stack_contents(), &[-1, 0, -1, 0, 65]);
    
    vm.execute_line("65 TO-LOWER").unwrap(); // 'A' -> 'a' (97)
    assert_eq!(vm.stack_contents(), &[-1, 0, -1, 0, 65, 97]);
}

/// Test string length calculation and buffer operations
#[test]
fn test_string_length_and_buffers() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let buffer_program = r#"
        \ String buffer operations
        CREATE TEXT-BUFFER 256 ALLOT
        VARIABLE TEXT-LENGTH
        
        : CLEAR-BUFFER ( -- )
            0 TEXT-LENGTH !
            256 0 DO
                0 TEXT-BUFFER I + C!
            LOOP
        ;
        
        : ADD-CHAR ( ascii -- )
            TEXT-LENGTH @ DUP 255 < IF
                TEXT-BUFFER + C!
                TEXT-LENGTH @ 1 + TEXT-LENGTH !
            ELSE
                DROP
            THEN
        ;
        
        : GET-LENGTH ( -- length )
            TEXT-LENGTH @
        ;
        
        : GET-CHAR ( index -- ascii )
            TEXT-BUFFER + C@
        ;
        
        : COPY-STRING ( src-addr length -- )
            CLEAR-BUFFER
            0 DO
                DUP I + C@ ADD-CHAR
            LOOP
            DROP
        ;
    "#;
    
    vm.execute_program(buffer_program).unwrap();
    
    // Test buffer initialization
    vm.execute_line("CLEAR-BUFFER").unwrap();
    vm.execute_line("GET-LENGTH").unwrap();
    assert_eq!(vm.stack_contents(), &[0]);
    
    // Test adding characters
    vm.execute_line("72 ADD-CHAR").unwrap(); // 'H'
    vm.execute_line("101 ADD-CHAR").unwrap(); // 'e'
    vm.execute_line("108 ADD-CHAR").unwrap(); // 'l'
    vm.execute_line("108 ADD-CHAR").unwrap(); // 'l'
    vm.execute_line("111 ADD-CHAR").unwrap(); // 'o'
    
    vm.execute_line("GET-LENGTH").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 5]);
    
    // Test retrieving characters
    vm.execute_line("0 GET-CHAR").unwrap(); // Should get 'H' (72)
    assert_eq!(vm.stack_contents(), &[0, 5, 72]);
    
    vm.execute_line("4 GET-CHAR").unwrap(); // Should get 'o' (111)
    assert_eq!(vm.stack_contents(), &[0, 5, 72, 111]);
}

/// Test word parsing and tokenization
#[test]
fn test_word_parsing() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let parsing_program = r#"
        \ Simple word parsing simulation
        CREATE PARSE-BUFFER 256 ALLOT
        VARIABLE PARSE-INDEX
        VARIABLE PARSE-LENGTH
        VARIABLE WORD-COUNT
        
        : INIT-PARSER ( -- )
            0 PARSE-INDEX !
            0 PARSE-LENGTH !
            0 WORD-COUNT !
        ;
        
        : IS-SPACE? ( ascii -- flag )
            DUP 32 = SWAP 9 = OR  \ Space or tab
        ;
        
        : SKIP-SPACES ( -- )
            BEGIN
                PARSE-INDEX @ PARSE-LENGTH @ < IF
                    PARSE-BUFFER PARSE-INDEX @ + C@
                    IS-SPACE?
                ELSE
                    0
                THEN
            WHILE
                PARSE-INDEX @ 1 + PARSE-INDEX !
            REPEAT
        ;
        
        : FIND-WORD-END ( -- end-index )
            PARSE-INDEX @
            BEGIN
                DUP PARSE-LENGTH @ < IF
                    PARSE-BUFFER OVER + C@
                    IS-SPACE? 0=
                ELSE
                    0
                THEN
            WHILE
                1 +
            REPEAT
        ;
        
        : PARSE-WORD ( -- word-start word-length | 0 0 )
            SKIP-SPACES
            PARSE-INDEX @ PARSE-LENGTH @ >= IF
                0 0  \ No more words
            ELSE
                PARSE-INDEX @ 
                FIND-WORD-END
                DUP PARSE-INDEX @ -
                ROT OVER
                PARSE-INDEX @ + PARSE-INDEX !
                WORD-COUNT @ 1 + WORD-COUNT !
            THEN
        ;
        
        : COUNT-WORDS ( text-addr length -- count )
            PARSE-LENGTH !
            PARSE-BUFFER SWAP CMOVE
            INIT-PARSER
            0
            BEGIN
                PARSE-WORD
                DUP 0<>
            WHILE
                2DROP 1 +
            REPEAT
            2DROP
        ;
    "#;
    
    vm.execute_program(parsing_program).unwrap();
    
    // Simulate parsing "hello world test" (we'll use ASCII codes)
    // For testing, we'll simulate the character array manually
    let hello_world_setup = r#"
        INIT-PARSER
        104 PARSE-BUFFER 0 + C!   \ 'h'
        101 PARSE-BUFFER 1 + C!   \ 'e'  
        108 PARSE-BUFFER 2 + C!   \ 'l'
        108 PARSE-BUFFER 3 + C!   \ 'l'
        111 PARSE-BUFFER 4 + C!   \ 'o'
        32  PARSE-BUFFER 5 + C!   \ ' '
        119 PARSE-BUFFER 6 + C!   \ 'w'
        111 PARSE-BUFFER 7 + C!   \ 'o'
        114 PARSE-BUFFER 8 + C!   \ 'r'
        108 PARSE-BUFFER 9 + C!   \ 'l'
        100 PARSE-BUFFER 10 + C!  \ 'd'
        11 PARSE-LENGTH !
    "#;
    
    vm.execute_program(hello_world_setup).unwrap();
    
    // Parse first word
    vm.execute_line("PARSE-WORD").unwrap();
    let contents = vm.stack_contents();
    assert!(contents.len() >= 2);
    assert_eq!(contents[contents.len()-1], 5); // Length of "hello"
    assert_eq!(contents[contents.len()-2], 0); // Start index
    
    // Parse second word
    vm.execute_line("PARSE-WORD").unwrap();
    let contents = vm.stack_contents();
    assert!(contents.len() >= 4);
    assert_eq!(contents[contents.len()-1], 5); // Length of "world"
    assert_eq!(contents[contents.len()-2], 6); // Start index after space
}

/// Test text search and pattern matching
#[test]
fn test_text_search() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let search_program = r#"
        \ Simple text search implementation
        : CHAR-MATCH? ( text-addr pattern-addr -- flag )
            C@ SWAP C@ =
        ;
        
        : PATTERN-MATCH? ( text-addr pattern-addr pattern-len -- flag )
            0 DO
                2DUP I + SWAP I + CHAR-MATCH? 0= IF
                    2DROP 0 UNLOOP EXIT
                THEN
            LOOP
            2DROP -1
        ;
        
        : FIND-PATTERN ( text-addr text-len pattern-addr pattern-len -- index|-1 )
            ROT ROT OVER -          \ pattern-addr pattern-len text-addr search-len
            0 DO
                3 PICK 3 PICK 2 PICK I + 3 PICK PATTERN-MATCH? IF
                    2DROP 2DROP I UNLOOP EXIT
                THEN
            LOOP
            2DROP 2DROP -1
        ;
        
        \ Simple case-insensitive character comparison
        : CHAR-MATCH-CI? ( char1 char2 -- flag )
            \ Convert both to uppercase for comparison
            SWAP DUP 97 >= OVER 122 <= AND IF 32 - THEN
            SWAP DUP 97 >= OVER 122 <= AND IF 32 - THEN
            =
        ;
    "#;
    
    vm.execute_program(search_program).unwrap();
    
    // Test basic character matching
    vm.execute_line("65 65 CHAR-MATCH-CI?").unwrap(); // 'A' 'A' -> true
    assert_eq!(vm.stack_contents(), &[-1]);
    
    vm.execute_line("65 97 CHAR-MATCH-CI?").unwrap(); // 'A' 'a' -> true
    assert_eq!(vm.stack_contents(), &[-1, -1]);
    
    vm.execute_line("65 66 CHAR-MATCH-CI?").unwrap(); // 'A' 'B' -> false  
    assert_eq!(vm.stack_contents(), &[-1, -1, 0]);
}

/// Test number to string conversion
#[test]
fn test_number_to_string() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let number_string_program = r#"
        \ Number to string conversion
        CREATE NUM-BUFFER 32 ALLOT
        VARIABLE NUM-LENGTH
        
        : CLEAR-NUM-BUFFER ( -- )
            0 NUM-LENGTH !
            32 0 DO
                0 NUM-BUFFER I + C!
            LOOP
        ;
        
        : ADD-DIGIT ( digit -- )
            48 +                    \ Convert to ASCII
            NUM-LENGTH @ NUM-BUFFER + C!
            NUM-LENGTH @ 1 + NUM-LENGTH !
        ;
        
        : REVERSE-BUFFER ( -- )
            NUM-LENGTH @ 2 / 0 DO
                NUM-BUFFER I + C@
                NUM-BUFFER NUM-LENGTH @ 1 - I - + C@
                NUM-BUFFER I + C!
                NUM-BUFFER NUM-LENGTH @ 1 - I - + C!
            LOOP
        ;
        
        : NUMBER>STRING ( n -- addr length )
            CLEAR-NUM-BUFFER
            DUP 0< IF
                ABS
                45 ADD-DIGIT  \ Add minus sign (ASCII 45)
            THEN
            
            DUP 0= IF
                DROP 48 ADD-DIGIT  \ Add '0'
            ELSE
                BEGIN
                    DUP 0>
                WHILE
                    DUP 10 MOD ADD-DIGIT
                    10 /
                REPEAT
                DROP
            THEN
            
            REVERSE-BUFFER
            NUM-BUFFER NUM-LENGTH @
        ;
        
        : PRINT-NUMBER ( n -- )
            NUMBER>STRING
            0 DO
                DUP I + C@ EMIT
            LOOP
            DROP
        ;
    "#;
    
    vm.execute_program(number_string_program).unwrap();
    
    // Test positive number conversion
    vm.execute_line("123 NUMBER>STRING").unwrap();
    let contents = vm.stack_contents();
    assert!(contents.len() >= 2);
    assert_eq!(contents[contents.len()-1], 3); // Length should be 3
    
    // Test zero conversion
    vm.execute_line("2DROP 0 NUMBER>STRING").unwrap();
    let contents = vm.stack_contents();
    assert_eq!(contents[contents.len()-1], 1); // Length should be 1
    
    // Test negative number conversion
    vm.execute_line("2DROP -45 NUMBER>STRING").unwrap();
    let contents = vm.stack_contents();
    assert_eq!(contents[contents.len()-1], 3); // Length should be 3 ("-45")
}

/// Test string comparison operations
#[test]
fn test_string_comparison() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let comparison_program = r#"
        \ String comparison operations
        : STRING-COMPARE ( addr1 len1 addr2 len2 -- flag )
            ROT ROT 2DUP <> IF       \ Different lengths
                2DROP 2DROP 0 EXIT
            THEN
            
            0 DO
                OVER I + C@ OVER I + C@ <> IF
                    2DROP 0 UNLOOP EXIT
                THEN
            LOOP
            2DROP -1
        ;
        
        : STRING-COMPARE-CI ( addr1 len1 addr2 len2 -- flag )
            \ Case-insensitive string comparison
            ROT ROT 2DUP <> IF       \ Different lengths
                2DROP 2DROP 0 EXIT
            THEN
            
            0 DO
                OVER I + C@ DUP 97 >= OVER 122 <= AND IF 32 - THEN
                OVER I + C@ DUP 97 >= OVER 122 <= AND IF 32 - THEN
                <> IF
                    2DROP 0 UNLOOP EXIT
                THEN
            LOOP
            2DROP -1
        ;
        
        : STRING-PREFIX? ( text-addr text-len prefix-addr prefix-len -- flag )
            2DUP ROT ROT > IF        \ Prefix longer than text
                2DROP 2DROP 0 EXIT
            THEN
            
            0 DO
                OVER I + C@ OVER I + C@ <> IF
                    2DROP 2DROP 0 UNLOOP EXIT
                THEN
            LOOP
            2DROP 2DROP -1
        ;
    "#;
    
    vm.execute_program(comparison_program).unwrap();
    
    // Set up test strings manually (simplified for testing)
    let string_setup = r#"
        CREATE STR1 72 C, 101 C, 108 C, 108 C, 111 C,        \ "Hello"
        CREATE STR2 72 C, 101 C, 108 C, 108 C, 111 C,        \ "Hello" 
        CREATE STR3 104 C, 101 C, 108 C, 108 C, 111 C,       \ "hello"
        CREATE STR4 72 C, 101 C, 108 C,                       \ "Hel"
    "#;
    
    vm.execute_program(string_setup).unwrap();
    
    // Test exact string comparison
    vm.execute_line("STR1 5 STR2 5 STRING-COMPARE").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // Should be equal
    
    // Test case-sensitive vs case-insensitive
    vm.execute_line("STR1 5 STR3 5 STRING-COMPARE").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0]); // Should not be equal (case sensitive)
    
    vm.execute_line("STR1 5 STR3 5 STRING-COMPARE-CI").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0, -1]); // Should be equal (case insensitive)
    
    // Test prefix matching
    vm.execute_line("STR1 5 STR4 3 STRING-PREFIX?").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0, -1, -1]); // "Hel" is prefix of "Hello"
}

/// Test CSV parsing simulation
#[test]
fn test_csv_parsing() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let csv_program = r#"
        \ Simple CSV parsing (comma-separated values)
        VARIABLE CSV-INDEX
        VARIABLE CSV-LENGTH
        CREATE CSV-BUFFER 256 ALLOT
        
        : INIT-CSV ( text-addr length -- )
            CSV-LENGTH !
            CSV-BUFFER SWAP CMOVE
            0 CSV-INDEX !
        ;
        
        : IS-COMMA? ( ascii -- flag )
            44 =  \ ASCII comma
        ;
        
        : IS-NEWLINE? ( ascii -- flag )
            DUP 10 = SWAP 13 = OR  \ LF or CR
        ;
        
        : FIND-NEXT-DELIMITER ( -- index )
            CSV-INDEX @
            BEGIN
                DUP CSV-LENGTH @ < IF
                    CSV-BUFFER OVER + C@
                    DUP IS-COMMA? SWAP IS-NEWLINE? OR 0=
                ELSE
                    0
                THEN
            WHILE
                1 +
            REPEAT
        ;
        
        : PARSE-CSV-FIELD ( -- field-addr field-length )
            CSV-INDEX @ DUP
            FIND-NEXT-DELIMITER
            OVER - DUP >R
            CSV-BUFFER ROT + SWAP
            FIND-NEXT-DELIMITER 1 + CSV-INDEX !
            R>
        ;
        
        : COUNT-CSV-FIELDS ( text-addr length -- count )
            INIT-CSV
            0
            BEGIN
                CSV-INDEX @ CSV-LENGTH @ <
            WHILE
                PARSE-CSV-FIELD 2DROP
                1 +
            REPEAT
        ;
    "#;
    
    vm.execute_program(csv_program).unwrap();
    
    // Simulate "abc,def,ghi" CSV data
    let csv_setup = r#"
        97  CSV-BUFFER 0 + C!   \ 'a'
        98  CSV-BUFFER 1 + C!   \ 'b'
        99  CSV-BUFFER 2 + C!   \ 'c'
        44  CSV-BUFFER 3 + C!   \ ','
        100 CSV-BUFFER 4 + C!   \ 'd'
        101 CSV-BUFFER 5 + C!   \ 'e'
        102 CSV-BUFFER 6 + C!   \ 'f'
        44  CSV-BUFFER 7 + C!   \ ','
        103 CSV-BUFFER 8 + C!   \ 'g'
        104 CSV-BUFFER 9 + C!   \ 'h'
        105 CSV-BUFFER 10 + C!  \ 'i'
        11 CSV-LENGTH !
        0 CSV-INDEX !
    "#;
    
    vm.execute_program(csv_setup).unwrap();
    
    // Parse first field
    vm.execute_line("PARSE-CSV-FIELD").unwrap();
    let contents = vm.stack_contents();
    assert!(contents.len() >= 2);
    assert_eq!(contents[contents.len()-1], 3); // Length of "abc"
    
    // Parse second field  
    vm.execute_line("2DROP PARSE-CSV-FIELD").unwrap();
    let contents = vm.stack_contents();
    assert_eq!(contents[contents.len()-1], 3); // Length of "def"
    
    // Parse third field
    vm.execute_line("2DROP PARSE-CSV-FIELD").unwrap();
    let contents = vm.stack_contents();
    assert_eq!(contents[contents.len()-1], 3); // Length of "ghi"
}

/// Test text formatting and alignment
#[test]
fn test_text_formatting() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let formatting_program = r#"
        \ Text formatting and alignment
        : PAD-LEFT ( text-addr text-len width pad-char -- )
            SWAP DUP ROT SWAP - DUP 0> IF
                0 DO
                    2 PICK EMIT
                LOOP
            ELSE
                DROP
            THEN
            DROP
            0 DO
                DUP I + C@ EMIT
            LOOP
            DROP
        ;
        
        : PAD-RIGHT ( text-addr text-len width pad-char -- )
            >R >R
            0 DO
                DUP I + C@ EMIT
            LOOP
            DROP
            R> R>
            SWAP OVER SWAP - DUP 0> IF
                0 DO
                    DUP EMIT
                LOOP
            ELSE
                DROP
            THEN
            DROP
        ;
        
        : CENTER-TEXT ( text-addr text-len width pad-char -- )
            SWAP DUP ROT SWAP - DUP 0> IF
                2 / DUP >R
                0 DO
                    2 PICK EMIT
                LOOP
                R>
                0 DO
                    DUP I + C@ EMIT
                LOOP
                DROP
                SWAP OVER SWAP - R> - DUP 0> IF
                    0 DO
                        2 PICK EMIT
                    LOOP
                ELSE
                    DROP
                THEN
                DROP
            ELSE
                2DROP
                0 DO
                    DUP I + C@ EMIT
                LOOP
                DROP
            THEN
        ;
        
        : REPEAT-CHAR ( char count -- )
            0 DO
                DUP EMIT
            LOOP
            DROP
        ;
        
        : PRINT-SEPARATOR ( width char -- )
            SWAP REPEAT-CHAR CR
        ;
    "#;
    
    vm.execute_program(formatting_program).unwrap();
    
    // Test basic character repetition
    vm.execute_line("42 5 REPEAT-CHAR").unwrap(); // Print 5 asterisks
    let output = vm.get_output();
    assert!(output.contains("*"));
    
    vm.clear_output();
    
    // Test separator line
    vm.execute_line("10 45 PRINT-SEPARATOR").unwrap(); // 10 dashes + newline
    let output = vm.get_output();
    assert!(output.len() > 0);
}

/// Performance test for text processing operations
#[test]
fn test_text_processing_performance() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    // Load character classification program
    let char_program = r#"
        : IS-DIGIT? ( ascii -- flag )
            DUP 48 >= SWAP 57 <= AND
        ;
        
        : PROCESS-TEXT ( -- )
            100 0 DO
                I 48 + IS-DIGIT? DROP  \ Check if character is digit
            LOOP
        ;
    "#;
    
    vm.execute_program(char_program).unwrap();
    
    // Measure performance
    let start_time = Instant::now();
    for _ in 0..100 {
        vm.execute_line("PROCESS-TEXT").unwrap();
    }
    let elapsed = start_time.elapsed();
    
    println!("Text processing performance: 10,000 character classifications in {:?}", elapsed);
    
    // Should complete within reasonable time
    assert!(elapsed.as_millis() < 1000, "Text processing too slow: {:?}", elapsed);
}

/// Test edge cases and error conditions
#[test]
fn test_text_processing_edge_cases() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let edge_case_program = r#"
        CREATE EMPTY-STRING
        CREATE SINGLE-CHAR 65 C,  \ 'A'
        
        : SAFE-CHAR-ACCESS ( addr index -- char|0 )
            DUP 0< IF
                2DROP 0
            ELSE
                + C@
            THEN
        ;
        
        : STRING-LENGTH-SAFE ( addr max-len -- actual-len )
            0 >R
            BEGIN
                DUP R@ + C@ DUP 0<> SWAP
                R@ ROT < AND
            WHILE
                R> 1 + >R
            REPEAT
            DROP R>
        ;
    "#;
    
    vm.execute_program(edge_case_program).unwrap();
    
    // Test safe character access
    vm.execute_line("SINGLE-CHAR 0 SAFE-CHAR-ACCESS").unwrap();
    assert_eq!(vm.stack_contents(), &[65]); // Should get 'A'
    
    vm.execute_line("SINGLE-CHAR -1 SAFE-CHAR-ACCESS").unwrap();
    assert_eq!(vm.stack_contents(), &[65, 0]); // Should get 0 for negative index
    
    // Test empty string handling
    vm.execute_line("EMPTY-STRING 10 STRING-LENGTH-SAFE").unwrap();
    assert_eq!(vm.stack_contents(), &[65, 0, 0]); // Should get 0 length
}

/// Test complex text analysis
#[test]
fn test_text_analysis() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let analysis_program = r#"
        \ Text analysis functions
        VARIABLE CHAR-COUNT
        VARIABLE DIGIT-COUNT
        VARIABLE ALPHA-COUNT
        VARIABLE SPACE-COUNT
        
        : RESET-COUNTERS ( -- )
            0 CHAR-COUNT !
            0 DIGIT-COUNT !
            0 ALPHA-COUNT !
            0 SPACE-COUNT !
        ;
        
        : ANALYZE-CHAR ( ascii -- )
            CHAR-COUNT @ 1 + CHAR-COUNT !
            DUP 48 >= OVER 57 <= AND IF
                DIGIT-COUNT @ 1 + DIGIT-COUNT !
            THEN
            DUP DUP 65 >= SWAP 90 <= AND
            OVER DUP 97 >= SWAP 122 <= AND OR IF
                ALPHA-COUNT @ 1 + ALPHA-COUNT !
            THEN
            32 = IF
                SPACE-COUNT @ 1 + SPACE-COUNT !
            THEN
        ;
        
        : ANALYZE-TEXT ( addr length -- )
            RESET-COUNTERS
            0 DO
                DUP I + C@ ANALYZE-CHAR
            LOOP
            DROP
        ;
        
        : PRINT-ANALYSIS ( -- )
            ." Characters: " CHAR-COUNT @ . CR
            ." Digits: " DIGIT-COUNT @ . CR
            ." Letters: " ALPHA-COUNT @ . CR
            ." Spaces: " SPACE-COUNT @ . CR
        ;
        
        : TEXT-STATISTICS ( addr length -- chars digits letters spaces )
            ANALYZE-TEXT
            CHAR-COUNT @ DIGIT-COUNT @ ALPHA-COUNT @ SPACE-COUNT @
        ;
    "#;
    
    vm.execute_program(analysis_program).unwrap();
    
    // Create test text: "Hello World 123"
    let test_text_setup = r#"
        CREATE TEST-TEXT 
        72 C, 101 C, 108 C, 108 C, 111 C,        \ "Hello"
        32 C,                                     \ " "
        87 C, 111 C, 114 C, 108 C, 100 C,        \ "World"
        32 C,                                     \ " "
        49 C, 50 C, 51 C,                        \ "123"
    "#;
    
    vm.execute_program(test_text_setup).unwrap();
    
    // Analyze the test text
    vm.execute_line("TEST-TEXT 15 TEXT-STATISTICS").unwrap();
    
    let contents = vm.stack_contents();
    assert!(contents.len() >= 4);
    
    // Check results: "Hello World 123" has 15 chars, 3 digits, 10 letters, 2 spaces
    assert_eq!(contents[contents.len()-4], 15); // Total characters
    assert_eq!(contents[contents.len()-3], 3);  // Digits
    assert_eq!(contents[contents.len()-2], 10); // Letters  
    assert_eq!(contents[contents.len()-1], 2);  // Spaces
}