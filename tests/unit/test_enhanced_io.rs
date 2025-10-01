use rforth::core::vm::ForthVM;

fn main() {
    let mut vm = ForthVM::new_minimal();
    
    println!("Testing enhanced I/O words (.R, U., ?)...\n");
    
    // Test .R (dot-R) - right-justified printing
    println!("1. Testing .R (right-justified printing):");
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("42 5 .R") {
        eprintln!("Error testing .R: {:?}", e);
        return;
    }
    println!("   42 5 .R outputs: '{}'", vm.get_output());
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("123 8 .R") {
        eprintln!("Error testing .R with larger field: {:?}", e);
        return;
    }
    println!("   123 8 .R outputs: '{}'", vm.get_output());
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("7 2 .R") {
        eprintln!("Error testing .R with smaller field: {:?}", e);
        return;
    }
    println!("   7 2 .R outputs: '{}'", vm.get_output());
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("-456 10 .R") {
        eprintln!("Error testing .R with negative number: {:?}", e);
        return;
    }
    println!("   -456 10 .R outputs: '{}'", vm.get_output());
    
    // Test U. (unsigned dot) - unsigned printing
    println!("\n2. Testing U. (unsigned printing):");
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("42 U.") {
        eprintln!("Error testing U.: {:?}", e);
        return;
    }
    println!("   42 U. outputs: '{}'", vm.get_output());
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("-1 U.") {
        eprintln!("Error testing U. with -1: {:?}", e);
        return;
    }
    println!("   -1 U. outputs: '{}'", vm.get_output());
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("-100 U.") {
        eprintln!("Error testing U. with negative: {:?}", e);
        return;
    }
    println!("   -100 U. outputs: '{}'", vm.get_output());
    
    // Test ? (question) - memory access placeholder
    println!("\n3. Testing ? (memory access - placeholder):");
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("1000 ?") {
        eprintln!("Error testing ?: {:?}", e);
        return;
    }
    println!("   1000 ? outputs: '{}'", vm.get_output());
    
    // Test combinations
    println!("\n4. Testing combinations:");
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("10 0 DO I 3 .R LOOP CR") {
        eprintln!("Error testing .R in loop: {:?}", e);
        return;
    }
    println!("   Numbers 0-9 with .R formatting:");
    println!("   '{}'", vm.get_output());
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("5 0 DO I U. LOOP CR") {
        eprintln!("Error testing U. in loop: {:?}", e);
        return;
    }
    println!("   Numbers 0-4 with U. formatting:");
    println!("   '{}'", vm.get_output());
    
    // Demonstrate formatted table
    println!("\n5. Creating a formatted table with .R:");
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("10 1 DO I 4 .R I DUP * 6 .R I DUP DUP * * 8 .R CR LOOP") {
        eprintln!("Error creating table: {:?}", e);
        return;
    }
    println!("   Table of numbers, squares, and cubes:");
    print!("   {}", vm.get_output());
    
    println!("\nEnhanced I/O words test completed successfully!");
    println!("\nImplemented words:");
    println!("  ✅ .R ( n width -- ) - Right-justified number printing");
    println!("  ✅ U. ( u -- ) - Unsigned number printing");
    println!("  ⚠️  ? ( addr -- ) - Memory access (placeholder implementation)");
}
