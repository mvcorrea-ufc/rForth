use rforth::core::vm::ForthVM;

fn main() {
    println!("=== Control Structure Robustness Analysis ===");
    
    // Test 1: Control Stack Limits
    println!("\n1. Testing Control Stack Depth Limits");
    test_control_stack_limits();
    
    // Test 2: Loop Nesting Limits
    println!("\n2. Testing Loop Nesting Limits");
    test_loop_nesting_limits();
    
    // Test 3: IF/THEN Nesting Limits
    println!("\n3. Testing IF/THEN Nesting Limits");
    test_if_then_nesting_limits();
    
    // Test 4: Mixed Control Structure Stress
    println!("\n4. Testing Mixed Control Structure Stress");
    test_mixed_control_stress();
    
    // Test 5: Edge Case Scenarios
    println!("\n5. Testing Edge Case Scenarios");
    test_edge_cases();
}

fn test_control_stack_limits() {
    let mut vm = ForthVM::new_minimal();
    
    // Test maximum IF nesting depth
    let max_depth = 32; // Based on MAX_CONTROL_STACK_DEPTH
    println!("  Testing maximum IF nesting depth: {}", max_depth);
    
    // Build nested IF structure
    let mut code = String::new();
    for i in 0..max_depth {
        code.push_str(&format!("{} IF ", i % 2)); // Alternate 0/1 for true/false
    }
    for _ in 0..max_depth {
        code.push_str("THEN ");
    }
    
    match vm.execute_line(&code) {
        Ok(_) => println!("  ✅ Successfully handled {} nested IFs", max_depth),
        Err(e) => println!("  ❌ Failed at depth {}: {:?}", max_depth, e),
    }
    
    // Test beyond limit
    let beyond_limit = max_depth + 5;
    let mut code = String::new();
    for i in 0..beyond_limit {
        code.push_str(&format!("{} IF ", i % 2));
    }
    for _ in 0..beyond_limit {
        code.push_str("THEN ");
    }
    
    match vm.execute_line(&code) {
        Ok(_) => println!("  ⚠️  Unexpectedly handled {} nested IFs (beyond limit)", beyond_limit),
        Err(e) => println!("  ✅ Correctly rejected {} nested IFs: {:?}", beyond_limit, e),
    }
}

fn test_loop_nesting_limits() {
    let mut vm = ForthVM::new_minimal();
    
    // Test 4-level loop nesting (I, J, K, L indices)
    println!("  Testing 4-level loop nesting with all indices");
    
    let code = "2 0 DO 2 0 DO 2 0 DO 2 0 DO I J K L + + + . LOOP LOOP LOOP LOOP";
    match vm.execute_line(code) {
        Ok(_) => println!("  ✅ Successfully executed 4-level nested loops"),
        Err(e) => println!("  ❌ Failed 4-level nested loops: {:?}", e),
    }
    
    // Test beyond 4 levels
    println!("  Testing 5-level loop nesting (beyond supported indices)");
    let code = "2 0 DO 2 0 DO 2 0 DO 2 0 DO 2 0 DO I . LOOP LOOP LOOP LOOP LOOP";
    match vm.execute_line(code) {
        Ok(_) => println!("  ⚠️  Unexpectedly handled 5-level nested loops"),
        Err(e) => println!("  ✅ Correctly limited to 4-level nesting: {:?}", e),
    }
}

fn test_if_then_nesting_limits() {
    let mut vm = ForthVM::new_minimal();
    
    // Test progressive nesting depths
    for depth in [1, 5, 10, 16, 20, 25, 30, 32, 35].iter() {
        let mut code = String::new();
        
        // Build nested IF structure with actual logic
        for i in 0..*depth {
            code.push_str(&format!("{} IF ", if i % 3 == 0 { 1 } else { 0 }));
        }
        code.push_str("42 ");
        for _ in 0..*depth {
            code.push_str("THEN ");
        }
        code.push_str(". ");
        
        match vm.execute_line(&code) {
            Ok(_) => println!("  ✅ Depth {}: Success", depth),
            Err(e) => {
                println!("  ❌ Depth {}: Failed - {:?}", depth, e);
                break;
            }
        }
    }
}

fn test_mixed_control_stress() {
    let mut vm = ForthVM::new_minimal();
    
    // Test mixed IF and DO/LOOP nesting
    println!("  Testing mixed IF and DO/LOOP structures");
    
    let code = r#"
        1 IF
            3 0 DO
                I 2 = IF
                    I .
                ELSE
                    I 1 + .
                THEN
            LOOP
        ELSE
            99 .
        THEN
    "#;
    
    match vm.execute_line(code) {
        Ok(_) => println!("  ✅ Mixed control structures successful"),
        Err(e) => println!("  ❌ Mixed control structures failed: {:?}", e),
    }
    
    // Test pathological case: deeply nested mixed structures
    println!("  Testing pathological mixed nesting");
    let mut code = String::new();
    code.push_str("1 IF ");
    for i in 0..8 {
        code.push_str(&format!("3 0 DO {} IF ", i % 2));
    }
    code.push_str("42 ");
    for _ in 0..8 {
        code.push_str("THEN LOOP ");
    }
    code.push_str("THEN ");
    
    match vm.execute_line(&code) {
        Ok(_) => println!("  ✅ Pathological mixed nesting successful"),
        Err(e) => println!("  ❌ Pathological mixed nesting failed: {:?}", e),
    }
}

fn test_edge_cases() {
    let mut vm = ForthVM::new_minimal();
    
    // Test 1: Empty IF blocks
    println!("  Testing empty IF blocks");
    match vm.execute_line("1 IF THEN") {
        Ok(_) => println!("  ✅ Empty IF block handled"),
        Err(e) => println!("  ❌ Empty IF block failed: {:?}", e),
    }
    
    // Test 2: Empty loops
    println!("  Testing empty DO/LOOP");
    match vm.execute_line("0 0 DO LOOP") {
        Ok(_) => println!("  ✅ Empty loop handled"),
        Err(e) => println!("  ❌ Empty loop failed: {:?}", e),
    }
    
    // Test 3: Unmatched control structures
    println!("  Testing unmatched THEN");
    match vm.execute_line("THEN") {
        Ok(_) => println!("  ❌ Unmatched THEN incorrectly accepted"),
        Err(_) => println!("  ✅ Unmatched THEN correctly rejected"),
    }
    
    // Test 4: Unmatched LOOP
    println!("  Testing unmatched LOOP");
    match vm.execute_line("LOOP") {
        Ok(_) => println!("  ❌ Unmatched LOOP incorrectly accepted"),
        Err(_) => println!("  ✅ Unmatched LOOP correctly rejected"),
    }
    
    // Test 5: Zero-iteration loops
    println!("  Testing zero-iteration loop");
    match vm.execute_line("5 5 DO I . LOOP") {
        Ok(_) => println!("  ✅ Zero-iteration loop handled"),
        Err(e) => println!("  ❌ Zero-iteration loop failed: {:?}", e),
    }
}
