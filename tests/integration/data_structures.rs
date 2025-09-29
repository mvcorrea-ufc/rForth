//! Data Structures Integration Tests
//!
//! This module tests data structure simulations implemented in Forth
//! to validate rForth's capability for complex data manipulation.

use rforth::core::vm::ForthVM;
use rforth::ForthError;
use std::time::Instant;

/// Test stack data structure simulation
#[test]
fn test_stack_simulation() {
    let mut vm = ForthVM::new_minimal();
    
    // Implement a separate stack using memory simulation
    // We'll use variables to simulate memory addresses
    let stack_program = r#"
        \ Stack implementation using an array simulation
        VARIABLE STACK-PTR    \ Pointer to top of stack
        CREATE STACK-DATA 100 CELLS ALLOT \ Stack storage
        
        : STACK-INIT ( -- )
            STACK-DATA STACK-PTR !
        ;
        
        : STACK-PUSH ( n -- )
            STACK-PTR @ !              \ Store value at pointer
            STACK-PTR @ 1 CELLS +      \ Increment pointer
            STACK-PTR !
        ;
        
        : STACK-POP ( -- n )
            STACK-PTR @ 1 CELLS -      \ Decrement pointer
            DUP STACK-PTR !            \ Update pointer
            @                          \ Fetch value
        ;
        
        : STACK-EMPTY? ( -- flag )
            STACK-PTR @ STACK-DATA =
        ;
        
        : STACK-SIZE ( -- n )
            STACK-PTR @ STACK-DATA - 1 CELLS /
        ;
    "#;
    
    vm.execute_program(stack_program).unwrap();
    
    // Test stack operations
    vm.execute_line("STACK-INIT").unwrap();
    vm.execute_line("STACK-EMPTY?").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // Should be empty (true)
    
    vm.execute_line("DROP 10 STACK-PUSH").unwrap();
    vm.execute_line("20 STACK-PUSH").unwrap();
    vm.execute_line("30 STACK-PUSH").unwrap();
    
    vm.execute_line("STACK-SIZE").unwrap();
    assert_eq!(vm.stack_contents(), &[3]); // Size should be 3
    
    vm.execute_line("STACK-POP").unwrap();
    assert_eq!(vm.stack_contents(), &[3, 30]); // Should pop 30
    
    vm.execute_line("STACK-POP").unwrap();
    assert_eq!(vm.stack_contents(), &[3, 30, 20]); // Should pop 20
    
    vm.execute_line("STACK-SIZE").unwrap();
    assert_eq!(vm.stack_contents(), &[3, 30, 20, 1]); // Size should be 1
}

/// Test queue data structure simulation (FIFO)
#[test]
fn test_queue_simulation() {
    let mut vm = ForthVM::new_minimal();
    
    // Simple queue implementation using circular buffer concept
    let queue_program = r#"
        VARIABLE QUEUE-HEAD    \ Index of first element
        VARIABLE QUEUE-TAIL    \ Index after last element
        VARIABLE QUEUE-SIZE    \ Current number of elements
        CREATE QUEUE-DATA 10 CELLS ALLOT \ Queue storage (max 10 elements)
        
        : QUEUE-INIT ( -- )
            0 QUEUE-HEAD !
            0 QUEUE-TAIL !
            0 QUEUE-SIZE !
        ;
        
        : QUEUE-FULL? ( -- flag )
            QUEUE-SIZE @ 10 =
        ;
        
        : QUEUE-EMPTY? ( -- flag )
            QUEUE-SIZE @ 0=
        ;
        
        : QUEUE-ENQUEUE ( n -- )
            QUEUE-FULL? IF DROP EXIT THEN \ Exit if full
            QUEUE-DATA QUEUE-TAIL @ CELLS + ! \ Store at tail
            QUEUE-TAIL @ 1 + 10 MOD QUEUE-TAIL ! \ Increment tail (circular)
            QUEUE-SIZE @ 1 + QUEUE-SIZE !
        ;
        
        : QUEUE-DEQUEUE ( -- n )
            QUEUE-EMPTY? IF 0 EXIT THEN \ Return 0 if empty
            QUEUE-DATA QUEUE-HEAD @ CELLS + @ \ Get value at head
            QUEUE-HEAD @ 1 + 10 MOD QUEUE-HEAD ! \ Increment head (circular)
            QUEUE-SIZE @ 1 - QUEUE-SIZE !
        ;
        
        : QUEUE-COUNT ( -- n )
            QUEUE-SIZE @
        ;
    "#;
    
    vm.execute_program(queue_program).unwrap();
    
    // Test queue operations
    vm.execute_line("QUEUE-INIT").unwrap();
    vm.execute_line("QUEUE-EMPTY?").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // Should be empty
    
    // Enqueue some values
    vm.execute_line("DROP 10 QUEUE-ENQUEUE").unwrap();
    vm.execute_line("20 QUEUE-ENQUEUE").unwrap();
    vm.execute_line("30 QUEUE-ENQUEUE").unwrap();
    
    vm.execute_line("QUEUE-COUNT").unwrap();
    assert_eq!(vm.stack_contents(), &[3]); // Should have 3 elements
    
    // Dequeue in FIFO order
    vm.execute_line("QUEUE-DEQUEUE").unwrap();
    assert_eq!(vm.stack_contents(), &[3, 10]); // First in, first out
    
    vm.execute_line("QUEUE-DEQUEUE").unwrap();
    assert_eq!(vm.stack_contents(), &[3, 10, 20]); // Second element
    
    vm.execute_line("QUEUE-COUNT").unwrap();
    assert_eq!(vm.stack_contents(), &[3, 10, 20, 1]); // One element left
}

/// Test linked list simulation
#[test]
fn test_linked_list_simulation() {
    let mut vm = ForthVM::new_minimal();
    
    // Simple linked list using Forth's memory model
    let linked_list_program = r#"
        \ Node structure: VALUE NEXT
        : NODE-SIZE 2 CELLS ;
        
        VARIABLE LIST-HEAD    \ Pointer to first node
        VARIABLE NODE-POOL    \ Simple memory pool pointer
        CREATE MEMORY-POOL 100 CELLS ALLOT \ Memory for nodes
        
        : LIST-INIT ( -- )
            0 LIST-HEAD !
            MEMORY-POOL NODE-POOL !
        ;
        
        : ALLOC-NODE ( -- addr )
            NODE-POOL @
            NODE-POOL @ NODE-SIZE + NODE-POOL !
        ;
        
        : LIST-PREPEND ( value -- )
            ALLOC-NODE         \ Get memory for new node
            DUP >R             \ Save node address
            !                  \ Store value in node
            LIST-HEAD @ R@ 1 CELLS + ! \ Set next pointer
            R> LIST-HEAD !     \ Update head
        ;
        
        : LIST-LENGTH ( -- n )
            0 LIST-HEAD @      \ Counter and current node
            BEGIN
                DUP 0<>        \ While node exists
            WHILE
                SWAP 1 + SWAP  \ Increment counter
                1 CELLS + @    \ Get next node
            REPEAT
            DROP               \ Remove null pointer
        ;
        
        : LIST-FIND ( value -- addr|0 )
            LIST-HEAD @        \ Start at head
            BEGIN
                DUP 0<>        \ While node exists
            WHILE
                DUP @ OVER =   \ Check if value matches
                IF NIP EXIT THEN \ Found it
                1 CELLS + @    \ Get next node
            REPEAT
            DROP 0             \ Not found
        ;
        
        : LIST-CONTAINS? ( value -- flag )
            LIST-FIND 0<>
        ;
    "#;
    
    vm.execute_program(linked_list_program).unwrap();
    
    // Test linked list operations
    vm.execute_line("LIST-INIT").unwrap();
    vm.execute_line("LIST-LENGTH").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // Empty list
    
    // Add some elements
    vm.execute_line("10 LIST-PREPEND").unwrap();
    vm.execute_line("20 LIST-PREPEND").unwrap();
    vm.execute_line("30 LIST-PREPEND").unwrap();
    
    vm.execute_line("LIST-LENGTH").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 3]); // Should have 3 elements
    
    // Test search
    vm.execute_line("20 LIST-CONTAINS?").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 3, -1]); // Should find 20
    
    vm.execute_line("40 LIST-CONTAINS?").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 3, -1, 0]); // Should not find 40
}

/// Test array operations and manipulation
#[test]
fn test_array_operations() {
    let mut vm = ForthVM::new_minimal();
    
    let array_program = r#"
        CREATE MY-ARRAY 10 CELLS ALLOT
        
        : ARRAY-SET ( value index -- )
            CELLS MY-ARRAY + !
        ;
        
        : ARRAY-GET ( index -- value )
            CELLS MY-ARRAY + @
        ;
        
        : ARRAY-FILL ( value count -- )
            0 DO
                DUP I ARRAY-SET
            LOOP
            DROP
        ;
        
        : ARRAY-SUM ( count -- sum )
            0 SWAP 0 DO
                I ARRAY-GET +
            LOOP
        ;
        
        : ARRAY-REVERSE ( count -- )
            DUP 1 - 0 DO
                I ARRAY-GET
                DUP 2 PICK 1 - I - ARRAY-GET
                I ARRAY-SET
                2 PICK 1 - I - ARRAY-SET
            DUP 2 / +LOOP
            DROP
        ;
    "#;
    
    vm.execute_program(array_program).unwrap();
    
    // Fill array with values 1-5
    vm.execute_line("1 0 ARRAY-SET").unwrap();
    vm.execute_line("2 1 ARRAY-SET").unwrap();
    vm.execute_line("3 2 ARRAY-SET").unwrap();
    vm.execute_line("4 3 ARRAY-SET").unwrap();
    vm.execute_line("5 4 ARRAY-SET").unwrap();
    
    // Test array access
    vm.execute_line("2 ARRAY-GET").unwrap();
    assert_eq!(vm.stack_contents(), &[3]); // Should get value 3 at index 2
    
    // Test array sum
    vm.execute_line("5 ARRAY-SUM").unwrap();
    assert_eq!(vm.stack_contents(), &[3, 15]); // Sum of 1+2+3+4+5 = 15
    
    // Test array fill
    vm.execute_line("99 3 ARRAY-FILL").unwrap(); // Fill first 3 elements with 99
    vm.execute_line("0 ARRAY-GET").unwrap();
    assert_eq!(vm.stack_contents(), &[3, 15, 99]); // First element should be 99
}

/// Test sorting algorithm (bubble sort)
#[test]
fn test_bubble_sort() {
    let mut vm = ForthVM::new_minimal();
    
    let sort_program = r#"
        CREATE SORT-ARRAY 10 CELLS ALLOT
        
        : SORT-SET ( value index -- )
            CELLS SORT-ARRAY + !
        ;
        
        : SORT-GET ( index -- value )
            CELLS SORT-ARRAY + @
        ;
        
        : SORT-SWAP ( i j -- )
            OVER SORT-GET OVER SORT-GET  \ Get both values
            ROT SORT-SET                  \ Set value[j] = value[i]
            SORT-SET                      \ Set value[i] = value[j]
        ;
        
        : BUBBLE-SORT ( count -- )
            DUP 1 - 0 DO                 \ Outer loop
                DUP 1 - I - 0 DO         \ Inner loop
                    I SORT-GET I 1 + SORT-GET >
                    IF I I 1 + SORT-SWAP THEN
                LOOP
            LOOP
            DROP
        ;
        
        : SORT-PRINT ( count -- )
            0 DO
                I SORT-GET .
            LOOP
        ;
    "#;
    
    vm.execute_program(sort_program).unwrap();
    
    // Fill array with unsorted values
    vm.execute_line("5 0 SORT-SET").unwrap();
    vm.execute_line("2 1 SORT-SET").unwrap();
    vm.execute_line("8 2 SORT-SET").unwrap();
    vm.execute_line("1 3 SORT-SET").unwrap();
    vm.execute_line("9 4 SORT-SET").unwrap();
    
    // Sort the array
    vm.execute_line("5 BUBBLE-SORT").unwrap();
    
    // Check sorted values
    vm.execute_line("0 SORT-GET").unwrap();
    assert_eq!(vm.stack_contents(), &[1]); // First element should be 1
    
    vm.execute_line("1 SORT-GET").unwrap();
    assert_eq!(vm.stack_contents(), &[1, 2]); // Second element should be 2
    
    vm.execute_line("4 SORT-GET").unwrap();
    assert_eq!(vm.stack_contents(), &[1, 2, 9]); // Last element should be 9
}

/// Test binary search on sorted array
#[test]
fn test_binary_search() {
    let mut vm = ForthVM::new_minimal();
    
    let binary_search_program = r#"
        CREATE SEARCH-ARRAY 10 CELLS ALLOT
        
        : SEARCH-GET ( index -- value )
            CELLS SEARCH-ARRAY + @
        ;
        
        : SEARCH-SET ( value index -- )
            CELLS SEARCH-ARRAY + !
        ;
        
        : BINARY-SEARCH ( target count -- index|-1 )
            0 OVER 1 -                   \ low high target count
            BEGIN
                2 PICK 2 PICK <=         \ While low <= high
            WHILE
                2 PICK 2 PICK + 2 /      \ Calculate mid = (low + high) / 2
                DUP SEARCH-GET           \ Get array[mid]
                4 PICK                   \ Get target
                DUP ROT                  \ Compare target with array[mid]
                = IF                     \ If equal
                    >R 2DROP 2DROP R>    \ Clean stack and return mid
                    EXIT
                THEN
                < IF                     \ If target < array[mid]
                    1 - NIP              \ high = mid - 1
                ELSE                     \ If target > array[mid]
                    1 + SWAP DROP SWAP   \ low = mid + 1
                THEN
            REPEAT
            2DROP DROP -1                \ Not found
        ;
    "#;
    
    vm.execute_program(binary_search_program).unwrap();
    
    // Fill array with sorted values
    vm.execute_line("1 0 SEARCH-SET").unwrap();
    vm.execute_line("3 1 SEARCH-SET").unwrap();
    vm.execute_line("5 2 SEARCH-SET").unwrap();
    vm.execute_line("7 3 SEARCH-SET").unwrap();
    vm.execute_line("9 4 SEARCH-SET").unwrap();
    
    // Test binary search
    vm.execute_line("5 5 BINARY-SEARCH").unwrap();
    assert_eq!(vm.stack_contents(), &[2]); // Should find 5 at index 2
    
    vm.execute_line("1 5 BINARY-SEARCH").unwrap();
    assert_eq!(vm.stack_contents(), &[2, 0]); // Should find 1 at index 0
    
    vm.execute_line("6 5 BINARY-SEARCH").unwrap();
    assert_eq!(vm.stack_contents(), &[2, 0, -1]); // Should not find 6
}

/// Test hash table simulation (simple hash with linear probing)
#[test]
fn test_hash_table_simulation() {
    let mut vm = ForthVM::new_minimal();
    
    let hash_table_program = r#"
        \ Simple hash table with linear probing
        CREATE HASH-KEYS 16 CELLS ALLOT
        CREATE HASH-VALUES 16 CELLS ALLOT
        
        : HASH-INIT ( -- )
            16 0 DO
                0 I CELLS HASH-KEYS + !
                0 I CELLS HASH-VALUES + !
            LOOP
        ;
        
        : HASH-FUNC ( key -- index )
            15 AND  \ Simple hash: key % 16
        ;
        
        : HASH-PUT ( value key -- )
            HASH-FUNC                    \ Get initial index
            BEGIN
                DUP CELLS HASH-KEYS + @  \ Get key at index
                DUP 0= OVER 3 PICK = OR  \ Empty slot or same key
            WHILE
                DROP                     \ Remove old key
                2 PICK 2 PICK CELLS HASH-VALUES + ! \ Store value
                2 PICK OVER CELLS HASH-KEYS + !     \ Store key
                2DROP EXIT               \ Clean up and exit
            THEN
            DROP                         \ Remove key from comparison
            1 + 15 AND                   \ Next index (circular)
            \ Continue loop
        AGAIN
        ;
        
        : HASH-GET ( key -- value|0 )
            DUP HASH-FUNC                \ Get initial index
            BEGIN
                DUP CELLS HASH-KEYS + @  \ Get key at index
                DUP 0<>                  \ While slot not empty
            WHILE
                2 PICK = IF              \ If keys match
                    NIP DUP CELLS HASH-VALUES + @ \ Get value
                    SWAP DROP EXIT       \ Return value
                THEN
                DROP 1 + 15 AND          \ Next index
                \ Continue loop
            REPEAT
            3DROP 0                      \ Not found
        ;
    "#;
    
    vm.execute_program(hash_table_program).unwrap();
    
    // Test hash table operations
    vm.execute_line("HASH-INIT").unwrap();
    
    // Insert some key-value pairs
    vm.execute_line("100 10 HASH-PUT").unwrap(); // key=10, value=100
    vm.execute_line("200 20 HASH-PUT").unwrap(); // key=20, value=200
    vm.execute_line("300 30 HASH-PUT").unwrap(); // key=30, value=300
    
    // Test retrieval
    vm.execute_line("10 HASH-GET").unwrap();
    assert_eq!(vm.stack_contents(), &[100]); // Should get value 100 for key 10
    
    vm.execute_line("20 HASH-GET").unwrap();
    assert_eq!(vm.stack_contents(), &[100, 200]); // Should get value 200 for key 20
    
    vm.execute_line("99 HASH-GET").unwrap();
    assert_eq!(vm.stack_contents(), &[100, 200, 0]); // Should get 0 for non-existent key
}

/// Performance test for data structure operations
#[test]
fn test_data_structure_performance() {
    let mut vm = ForthVM::new_minimal();
    
    // Simple stack performance test
    let stack_program = r#"
        VARIABLE PERF-STACK-PTR
        CREATE PERF-STACK 1000 CELLS ALLOT
        
        : PERF-STACK-INIT ( -- )
            PERF-STACK PERF-STACK-PTR !
        ;
        
        : PERF-STACK-PUSH ( n -- )
            PERF-STACK-PTR @ !
            PERF-STACK-PTR @ 1 CELLS +
            PERF-STACK-PTR !
        ;
        
        : PERF-STACK-POP ( -- n )
            PERF-STACK-PTR @ 1 CELLS -
            DUP PERF-STACK-PTR !
            @
        ;
    "#;
    
    vm.execute_program(stack_program).unwrap();
    vm.execute_line("PERF-STACK-INIT").unwrap();
    
    // Measure time for 1000 push operations
    let start_time = Instant::now();
    for i in 0..1000 {
        vm.execute_line(&format!("{} PERF-STACK-PUSH", i)).unwrap();
    }
    let push_time = start_time.elapsed();
    
    // Measure time for 1000 pop operations
    let start_time = Instant::now();
    for _ in 0..1000 {
        vm.execute_line("PERF-STACK-POP DROP").unwrap();
    }
    let pop_time = start_time.elapsed();
    
    println!("Stack performance: 1000 pushes in {:?}, 1000 pops in {:?}", push_time, pop_time);
    
    // Should complete within reasonable time
    assert!(push_time.as_millis() < 1000, "Push performance too slow: {:?}", push_time);
    assert!(pop_time.as_millis() < 1000, "Pop performance too slow: {:?}", pop_time);
}

/// Test memory management and cleanup
#[test]
fn test_memory_management() {
    let mut vm = ForthVM::new_minimal();
    
    // Test creating and releasing memory
    let memory_program = r#"
        VARIABLE MEM-POOL-PTR
        CREATE MEM-POOL 1000 CELLS ALLOT
        
        : MEM-INIT ( -- )
            MEM-POOL MEM-POOL-PTR !
        ;
        
        : MEM-ALLOC ( size -- addr )
            MEM-POOL-PTR @
            SWAP CELLS OVER +
            MEM-POOL-PTR !
        ;
        
        : MEM-RESET ( -- )
            MEM-POOL MEM-POOL-PTR !
        ;
        
        : MEM-USED ( -- bytes )
            MEM-POOL-PTR @ MEM-POOL -
        ;
    "#;
    
    vm.execute_program(memory_program).unwrap();
    
    vm.execute_line("MEM-INIT").unwrap();
    vm.execute_line("MEM-USED").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // No memory used initially
    
    vm.execute_line("10 MEM-ALLOC DROP").unwrap(); // Allocate 10 cells
    vm.execute_line("MEM-USED").unwrap();
    // Should have used 10 cells worth of memory
    let expected_bytes = 10 * std::mem::size_of::<i32>() as i32;
    assert_eq!(vm.stack_contents(), &[0, expected_bytes]);
    
    vm.execute_line("MEM-RESET").unwrap(); // Reset memory pool
    vm.execute_line("MEM-USED").unwrap();
    assert_eq!(vm.stack_contents(), &[0, expected_bytes, 0]); // Back to 0
}