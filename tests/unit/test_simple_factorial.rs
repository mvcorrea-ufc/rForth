use rforth::core::vm::ForthVM;

fn main() {
    let mut vm = ForthVM::new_minimal();
    
    println!("Testing simple factorial without control structures...\n");
    
    // First test: simple recursive call without IF/THEN
    println!("Define a simple recursive word that calls itself:");
    
    if let Err(e) = vm.execute_line(": TEST-RECURSION DUP . DUP 1 - DUP TEST-RECURSION ;") {
        println!("Error: {:?}", e);
        println!("This would cause infinite recursion, but at least we can see if DeferredCall works\n");
    }
    
    // Test simpler approach - factorial using multiplication
    println!("Define iterative factorial using mathematical approach:");
    
    // Define a word that just multiplies successive numbers
    if let Err(e) = vm.execute_line(": MULT-TEST 2 3 * . ;") {
        eprintln!("Error defining MULT-TEST: {:?}", e);
        return;
    }
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("MULT-TEST") {
        eprintln!("Error running MULT-TEST: {:?}", e);
    } else {
        println!("MULT-TEST output: {}", vm.get_output());
    }
    
    // Define factorial using DUP and arithmetic (simple case)
    if let Err(e) = vm.execute_line(": FACT-2 2 1 * ;") {
        eprintln!("Error defining FACT-2: {:?}", e);
        return;
    }
    
    if let Err(e) = vm.execute_line(": FACT-3 3 2 * 1 * ;") {
        eprintln!("Error defining FACT-3: {:?}", e);
        return;
    }
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("FACT-2 . CR FACT-3 . CR") {
        eprintln!("Error testing factorial: {:?}", e);
    } else {
        println!("Factorial test output: {}", vm.get_output());
    }
    
    // Test word calling other word
    if let Err(e) = vm.execute_line(": CALL-FACT-3 FACT-3 ;") {
        eprintln!("Error defining CALL-FACT-3: {:?}", e);
        return;
    }
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("CALL-FACT-3 . CR") {
        eprintln!("Error testing CALL-FACT-3: {:?}", e);
    } else {
        println!("CALL-FACT-3 output: {}", vm.get_output());
    }
    
    // Test saving and loading
    println!("Testing save/load...");
    vm.clear_output();
    if let Err(e) = vm.execute_line("SAVE-WORDS") {
        eprintln!("Error saving: {:?}", e);
    } else {
        println!("Save result: {}", vm.get_output());
    }
    
    println!("Simple factorial test completed!");
}
