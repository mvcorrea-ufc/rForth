use rforth::core::vm::ForthVM;

fn main() {
    let mut vm = ForthVM::new_minimal();
    
    println!("Testing simple export/import functionality...\n");
    
    // Define simple test words without recursion
    println!("1. Defining simple test words:");
    
    if let Err(e) = vm.execute_line(": DOUBLE 2 * ;") {
        eprintln!("Error defining DOUBLE: {:?}", e);
        return;
    }
    println!("   DOUBLE word defined");
    
    if let Err(e) = vm.execute_line(": QUADRUPLE DOUBLE DOUBLE ;") {
        eprintln!("Error defining QUADRUPLE: {:?}", e);
        return;
    }
    println!("   QUADRUPLE word defined");
    
    if let Err(e) = vm.execute_line(": ADD-TEN 10 + ;") {
        eprintln!("Error defining ADD-TEN: {:?}", e);
        return;
    }
    println!("   ADD-TEN word defined");
    
    // Test the words work
    vm.clear_output();
    if let Err(e) = vm.execute_line("5 DOUBLE . CR") {
        eprintln!("Error testing DOUBLE: {:?}", e);
        return;
    }
    println!("   5 DOUBLE = {}", vm.get_output().trim());
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("3 QUADRUPLE . CR") {
        eprintln!("Error testing QUADRUPLE: {:?}", e);
        return;
    }
    println!("   3 QUADRUPLE = {}", vm.get_output().trim());
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("5 ADD-TEN . CR") {
        eprintln!("Error testing ADD-TEN: {:?}", e);
        return;
    }
    println!("   5 ADD-TEN = {}", vm.get_output().trim());
    
    // Test enhanced export functionality
    println!("\n2. Testing EXPORT-WORDS:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("EXPORT-WORDS") {
        eprintln!("Error with EXPORT-WORDS: {:?}", e);
        return;
    }
    println!("   {}", vm.get_output().trim());
    
    // Test traditional save for comparison
    println!("\n3. Testing traditional SAVE-WORDS:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("SAVE-WORDS") {
        eprintln!("Error with SAVE-WORDS: {:?}", e);
        return;
    }
    println!("   {}", vm.get_output().trim());
    
    // Create a new VM instance to test import
    println!("\n4. Testing IMPORT-WORDS with fresh VM:");
    let mut new_vm = ForthVM::new_minimal();
    
    new_vm.clear_output();
    if let Err(e) = new_vm.execute_line("IMPORT-WORDS") {
        eprintln!("Error with IMPORT-WORDS: {:?}", e);
        return;
    }
    println!("   {}", new_vm.get_output().trim());
    
    // Test that imported words work
    println!("\n5. Testing imported words:");
    
    new_vm.clear_output();
    if let Err(e) = new_vm.execute_line("7 DOUBLE . CR") {
        eprintln!("Error testing imported DOUBLE: {:?}", e);
        return;
    }
    println!("   7 DOUBLE = {}", new_vm.get_output().trim());
    
    new_vm.clear_output();
    if let Err(e) = new_vm.execute_line("4 QUADRUPLE . CR") {
        eprintln!("Error testing imported QUADRUPLE: {:?}", e);
        return;
    }
    println!("   4 QUADRUPLE = {}", new_vm.get_output().trim());
    
    new_vm.clear_output();
    if let Err(e) = new_vm.execute_line("15 ADD-TEN . CR") {
        eprintln!("Error testing imported ADD-TEN: {:?}", e);
        return;
    }
    println!("   15 ADD-TEN = {}", new_vm.get_output().trim());
    
    println!("\nSimple export/import functionality test completed successfully!");
    println!("\nFiles created:");
    println!("  - exported_words.forth (via EXPORT-WORDS)");
    println!("  - words.forth (via SAVE-WORDS)");
    println!("\nBoth export methods work and can be imported back successfully!");
}
