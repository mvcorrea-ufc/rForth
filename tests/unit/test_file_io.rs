use rforth::core::vm::ForthVM;

fn main() {
    let mut vm = ForthVM::new_minimal();
    
    println!("Testing file I/O functionality...\n");
    
    // Define some words
    println!("Defining test words...");
    if let Err(e) = vm.execute_line(": DOUBLE 2 * ;") {
        eprintln!("Error defining DOUBLE: {:?}", e);
        return;
    }
    
    if let Err(e) = vm.execute_line(": QUADRUPLE DOUBLE DOUBLE ;") {
        eprintln!("Error defining QUADRUPLE: {:?}", e);
        return;
    }
    
    if let Err(e) = vm.execute_line(": TRIPLE 3 * ;") {
        eprintln!("Error defining TRIPLE: {:?}", e);
        return;
    }
    
    // Test the words
    println!("Testing defined words...");
    if let Err(e) = vm.execute_line("5 DOUBLE . CR") {
        eprintln!("Error testing DOUBLE: {:?}", e);
        return;
    }
    
    if let Err(e) = vm.execute_line("3 QUADRUPLE . CR") {
        eprintln!("Error testing QUADRUPLE: {:?}", e);
        return;
    }
    
    if let Err(e) = vm.execute_line("4 TRIPLE . CR") {
        eprintln!("Error testing TRIPLE: {:?}", e);
        return;
    }
    
    println!("Output so far: {}", vm.get_output());
    vm.clear_output();
    
    // Save words to file
    println!("Saving words to file...");
    if let Err(e) = vm.execute_line("SAVE-WORDS") {
        eprintln!("Error saving words: {:?}", e);
        return;
    }
    
    println!("Save output: {}", vm.get_output());
    vm.clear_output();
    
    // Reset VM and load words back
    println!("Resetting VM and loading words...");
    vm.reset();
    
    if let Err(e) = vm.execute_line("LOAD-WORDS") {
        eprintln!("Error loading words: {:?}", e);
        return;
    }
    
    println!("Load output: {}", vm.get_output());
    vm.clear_output();
    
    // Test loaded words
    println!("Testing loaded words...");
    if let Err(e) = vm.execute_line("7 DOUBLE . CR") {
        eprintln!("Error testing loaded DOUBLE: {:?}", e);
        return;
    }
    
    if let Err(e) = vm.execute_line("2 QUADRUPLE . CR") {
        eprintln!("Error testing loaded QUADRUPLE: {:?}", e);
        return;
    }
    
    println!("Final output: {}", vm.get_output());
    
    println!("File I/O test completed successfully!");
}
