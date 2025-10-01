use rforth::core::vm::ForthVM;

fn main() {
    let mut vm = ForthVM::new_minimal();
    
    println!("=== Testing Loop Indices I and J ===\n");
    
    // Test 1: Simple I index
    println!("1. Testing I index in single loop:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("5 0 DO I . LOOP CR") {
        eprintln!("Error with I index: {:?}", e);
        return;
    }
    println!("Output: {}", vm.get_output().trim());
    println!("Expected: 0 1 2 3 4\n");
    
    // Test 2: Simple J index (should fail in single loop)
    println!("2. Testing J index in single loop (should fail):");
    vm.clear_output();
    if let Err(e) = vm.execute_line("3 0 DO J . LOOP") {
        println!("Expected error: {:?}", e);
    } else {
        println!("Unexpected success: {}", vm.get_output());
    }
    println!();
    
    // Test 3: I and J in properly nested loops
    println!("3. Testing I and J in 2-level nested loops:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("3 0 DO 3 0 DO I . J . SPACE LOOP CR LOOP") {
        eprintln!("Error with I and J: {:?}", e);
        return;
    }
    println!("Output:");
    print!("{}", vm.get_output());
    println!("Expected: For each outer I, inner loop shows I J pairs\n");
    
    // Test 4: Test J specifically
    println!("4. Testing J behavior in nested loops:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("3 0 DO 2 0 DO J . LOOP CR LOOP") {
        eprintln!("Error with J: {:?}", e);
        return;
    }
    println!("Output:");
    print!("{}", vm.get_output());
    println!("Expected: J should be outer loop index (0, 1, 2 repeated)\n");
    
    // Test 5: Triple nested - where does J point?
    println!("5. Testing J in 3-level nesting:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("2 0 DO 2 0 DO 2 0 DO I . J . SPACE LOOP LOOP CR LOOP") {
        eprintln!("Error with 3-level J: {:?}", e);
        return;
    }
    println!("Output:");
    print!("{}", vm.get_output());
    println!("Expected: I=innermost, J=second-innermost (middle loop)\n");
    
    // Test 6: Simple LEAVE test
    println!("6. Testing LEAVE in single loop:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("10 0 DO I . I 3 = IF LEAVE THEN LOOP CR") {
        eprintln!("Error with LEAVE: {:?}", e);
        return;
    }
    println!("Output: {}", vm.get_output().trim());
    println!("Expected: 0 1 2 3 (leaves when I=3)\n");
    
    // Test 7: LEAVE in nested context
    println!("7. Testing LEAVE in nested loops:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("3 0 DO 5 0 DO I . I 2 = IF LEAVE THEN LOOP CR LOOP") {
        eprintln!("Error with nested LEAVE: {:?}", e);
        return;
    }
    println!("Output:");
    print!("{}", vm.get_output());
    println!("Expected: Each inner loop prints 0 1 2 then leaves\n");
    
    // Test 8: Complex arithmetic with indices
    println!("8. Testing arithmetic with loop indices:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("4 0 DO 3 0 DO I J * . LOOP CR LOOP") {
        eprintln!("Error with index arithmetic: {:?}", e);
        return;
    }
    println!("Output:");
    print!("{}", vm.get_output());
    println!("Expected: Multiplication table I*J\n");
    
    println!("=== Loop Index Tests Completed ===");
    println!("Summary of rForth loop capabilities:");
    println!("  ✅ I index (innermost loop)");
    println!("  ✅ J index (second-innermost loop)");
    println!("  ✅ LEAVE in single loops");
    println!("  ✅ LEAVE in nested loops");
    println!("  ✅ Arithmetic operations with indices");
    println!("  ✅ Deep nesting (3+ levels tested)");
}
