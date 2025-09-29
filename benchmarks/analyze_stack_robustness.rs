use rforth::core::vm::ForthVM;

fn main() {
    println!("=== Stack Robustness Analysis ===");
    
    // Test 1: Stack Overflow Detection
    println!("\n1. Testing Stack Overflow Detection");
    test_stack_overflow();
    
    // Test 2: Stack Underflow Detection
    println!("\n2. Testing Stack Underflow Detection");
    test_stack_underflow();
    
    // Test 3: Stack Capacity Limits
    println!("\n3. Testing Stack Capacity Limits");
    test_stack_capacity();
    
    // Test 4: Return Stack Limits
    println!("\n4. Testing Return Stack Limits");
    test_return_stack();
    
    // Test 5: Stack Recovery
    println!("\n5. Testing Stack Recovery");
    test_stack_recovery();
}

fn test_stack_overflow() {
    let mut vm = ForthVM::new_minimal();
    
    // Test gradual stack fill
    println!("  Testing gradual stack filling...");
    let mut count = 0;
    
    loop {
        let result = vm.execute_line("42");
        match result {
            Ok(_) => {
                count += 1;
                if count % 10 == 0 {
                    println!("    Stack depth: {}", count);
                }
                if count > 100 { // Safety limit for testing
                    println!("    Reached test limit of 100 items");
                    break;
                }
            }
            Err(e) => {
                println!("  ✅ Stack overflow detected at {} items: {:?}", count, e);
                break;
            }
        }
    }
    
    // Test stack depth reporting
    match vm.execute_line("DEPTH .") {
        Ok(_) => println!("  ✅ Stack depth reporting works"),
        Err(e) => println!("  ❌ Stack depth reporting failed: {:?}", e),
    }
}

fn test_stack_underflow() {
    let mut vm = ForthVM::new_minimal();
    
    // Test empty stack operations
    println!("  Testing empty stack operations...");
    
    let underflow_tests = [
        (".", "Print from empty stack"),
        ("DROP", "Drop from empty stack"),
        ("DUP", "Duplicate on empty stack"),
        ("SWAP", "Swap with empty stack"),
        ("+", "Add with empty stack"),
        ("-", "Subtract with empty stack"),
        ("*", "Multiply with empty stack"),
        ("/", "Divide with empty stack"),
    ];
    
    for (operation, description) in underflow_tests.iter() {
        match vm.execute_line(operation) {
            Ok(_) => println!("  ❌ {} should have failed: {}", operation, description),
            Err(e) => println!("  ✅ {} correctly detected underflow: {:?}", operation, e),
        }
    }
    
    // Test partial underflow (when stack has some items but operation needs more)
    println!("  Testing partial underflow...");
    vm.execute_line("CLEAR").unwrap(); // Clear any remaining items
    vm.execute_line("42").unwrap(); // Put one item on stack
    
    match vm.execute_line("SWAP") {
        Ok(_) => println!("  ❌ SWAP should have failed with only one item"),
        Err(e) => println!("  ✅ SWAP correctly detected underflow: {:?}", e),
    }
}

fn test_stack_capacity() {
    let mut vm = ForthVM::new_minimal();
    
    println!("  Testing stack capacity characteristics...");
    
    // Clear and test precise capacity
    vm.execute_line("CLEAR").unwrap();
    
    // Test known good capacity (should be 32 based on DEFAULT_STACK_SIZE)
    let test_capacity = 32;
    
    // Fill to known capacity
    for i in 0..test_capacity {
        match vm.execute_line(&format!("{}", i)) {
            Ok(_) => {
                if i % 8 == 7 {
                    println!("    Successfully pushed {} items", i + 1);
                }
            }
            Err(e) => {
                println!("  ✅ Stack capacity limit reached at {} items: {:?}", i, e);
                return;
            }
        }
    }
    
    println!("  Stack filled to {} items", test_capacity);
    
    // Test one more item (should overflow)
    match vm.execute_line("999") {
        Ok(_) => println!("  ⚠️  Stack accepted more than expected capacity"),
        Err(e) => println!("  ✅ Stack overflow at capacity+1: {:?}", e),
    }
}

fn test_return_stack() {
    let mut vm = ForthVM::new_minimal();
    
    println!("  Testing return stack limits...");
    
    // Define a recursive word to stress return stack
    let result = vm.execute_line(": RECURSIVE-TEST DUP 1 - DUP 0 > IF RECURSIVE-TEST THEN DROP ;");
    match result {
        Ok(_) => println!("    Recursive word defined successfully"),
        Err(e) => {
            println!("  ❌ Failed to define recursive word: {:?}", e);
            return;
        }
    }
    
    // Test increasing recursion depths
    for depth in [5, 10, 15, 20].iter() {
        match vm.execute_line(&format!("{} RECURSIVE-TEST", depth)) {
            Ok(_) => println!("  ✅ Recursion depth {} successful", depth),
            Err(e) => {
                println!("  ❌ Recursion failed at depth {}: {:?}", depth, e);
                break;
            }
        }
    }
}

fn test_stack_recovery() {
    let mut vm = ForthVM::new_minimal();
    
    println!("  Testing stack recovery after errors...");
    
    // Put some data on stack
    vm.execute_line("1 2 3 4 5").unwrap();
    println!("    Initial stack: 1 2 3 4 5");
    
    // Cause an underflow error
    let _ = vm.execute_line("DROP DROP DROP DROP DROP DROP"); // One extra DROP
    
    // Check if VM is still functional
    match vm.execute_line("42 .") {
        Ok(_) => println!("  ✅ VM recovered successfully after stack error"),
        Err(e) => println!("  ❌ VM failed to recover: {:?}", e),
    }
    
    // Test CLEAR recovery
    vm.execute_line("10 20 30").unwrap();
    vm.execute_line("CLEAR").unwrap();
    
    match vm.execute_line("DEPTH .") {
        Ok(_) => println!("  ✅ CLEAR command works for recovery"),
        Err(e) => println!("  ❌ CLEAR command failed: {:?}", e),
    }
    
    // Test division by zero recovery
    vm.execute_line("42 0").unwrap();
    let _ = vm.execute_line("/"); // Should fail with division by zero
    
    match vm.execute_line("99 .") {
        Ok(_) => println!("  ✅ VM recovered from division by zero"),
        Err(e) => println!("  ❌ VM failed to recover from division by zero: {:?}", e),
    }
}
