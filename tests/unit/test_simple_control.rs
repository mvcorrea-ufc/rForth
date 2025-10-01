use rforth::core::vm::ForthVM;

fn main() {
    println!("Testing simple control structures with optimal configuration...");
    
    let mut vm = ForthVM::new();
    println!("✅ VM created successfully");
    
    // Test 1: Simple IF/THEN
    println!("1. Testing simple IF/THEN...");
    vm.clear_output();
    match vm.execute_line("-1 IF 42 . THEN") {
        Ok(_) => println!("   ✅ Simple IF/THEN: {}", vm.get_output().trim()),
        Err(e) => println!("   ❌ Simple IF/THEN failed: {:?}", e),
    }
    
    // Test 2: Simple loop
    println!("2. Testing simple loop...");
    vm.clear_output();
    match vm.execute_line("3 0 DO I . LOOP") {
        Ok(_) => println!("   ✅ Simple loop: {}", vm.get_output().trim()),
        Err(e) => println!("   ❌ Simple loop failed: {:?}", e),
    }
    
    // Test 3: Simple arithmetic
    println!("3. Testing arithmetic...");
    vm.clear_output();
    match vm.execute_line("5 3 + .") {
        Ok(_) => println!("   ✅ Arithmetic: {}", vm.get_output().trim()),
        Err(e) => println!("   ❌ Arithmetic failed: {:?}", e),
    }
    
    // Test 4: Word definition
    println!("4. Testing word definition...");
    match vm.execute_line(": DOUBLE DUP + ;") {
        Ok(_) => {
            vm.clear_output();
            match vm.execute_line("5 DOUBLE .") {
                Ok(_) => println!("   ✅ Word definition: {}", vm.get_output().trim()),
                Err(e) => println!("   ❌ Word execution failed: {:?}", e),
            }
        },
        Err(e) => println!("   ❌ Word definition failed: {:?}", e),
    }
    
    println!("\nSimple control structure test complete!");
}