use rforth::core::vm::ForthVM;

fn main() {
    println!("Testing complex control structures with optimal configuration...");
    
    let mut vm = ForthVM::new();
    println!("✅ VM created successfully");
    
    // Test 1: Complex IF/ELSE chains
    println!("1. Testing complex IF/ELSE chains...");
    vm.clear_output();
    match vm.execute_line("2 DUP 1 = IF DROP 11 ELSE DUP 2 = IF DROP 22 ELSE DUP 3 = IF DROP 33 ELSE 44 THEN THEN THEN .") {
        Ok(_) => println!("   ✅ Complex IF/ELSE: {}", vm.get_output().trim()),
        Err(e) => println!("   ❌ Complex IF/ELSE failed: {:?}", e),
    }
    
    // Test 2: Nested loops
    println!("2. Testing nested loops...");
    vm.clear_output();
    match vm.execute_line("0 3 0 DO 2 0 DO I J + . LOOP LOOP") {
        Ok(_) => println!("   ✅ Nested loops: {}", vm.get_output().trim()),
        Err(e) => println!("   ❌ Nested loops failed: {:?}", e),
    }
    
    // Test 3: IF inside loops
    println!("3. Testing IF inside loops...");
    vm.clear_output();
    match vm.execute_line("5 0 DO I DUP 2 = IF DUP . THEN DROP LOOP") {
        Ok(_) => println!("   ✅ IF inside loops: {}", vm.get_output().trim()),
        Err(e) => println!("   ❌ IF inside loops failed: {:?}", e),
    }
    
    // Test 4: Complex word definition
    println!("4. Testing complex word definition...");
    match vm.execute_line(": COMPLEX-WORD DUP 0< IF NEGATE ELSE DUP 10 > IF 10 * THEN THEN ;") {
        Ok(_) => {
            vm.clear_output();
            match vm.execute_line("-5 COMPLEX-WORD . 15 COMPLEX-WORD . 3 COMPLEX-WORD .") {
                Ok(_) => println!("   ✅ Complex word: {}", vm.get_output().trim()),
                Err(e) => println!("   ❌ Complex word execution failed: {:?}", e),
            }
        },
        Err(e) => println!("   ❌ Complex word definition failed: {:?}", e),
    }
    
    // Test 5: Performance test with moderate iterations
    println!("5. Testing moderate performance...");
    vm.clear_output();
    match vm.execute_line("0 100 0 DO I + LOOP .") {
        Ok(_) => println!("   ✅ 100 iterations: {}", vm.get_output().trim()),
        Err(e) => println!("   ❌ Performance test failed: {:?}", e),
    }
    
    println!("\nComplex control structure test complete!");
}