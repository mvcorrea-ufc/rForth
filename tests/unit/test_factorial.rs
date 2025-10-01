use rforth::core::vm::ForthVM;

fn main() {
    let mut vm = ForthVM::new_minimal();
    
    println!("Testing factorial recursive algorithm...\n");
    
    // Define factorial recursively
    println!("Defining FACTORIAL word...");
    let factorial_def = r#"
: FACTORIAL 
  DUP 1 <= IF 
    DROP 1 
  ELSE 
    DUP 1 - FACTORIAL * 
  THEN ;
"#;
    
    if let Err(e) = vm.execute_program(factorial_def) {
        eprintln!("Error defining FACTORIAL: {:?}", e);
        return;
    }
    
    println!("FACTORIAL defined successfully!\n");
    
    // Test factorial with various inputs
    let test_cases = vec![0, 1, 2, 3, 4, 5, 6];
    let expected = vec![1, 1, 2, 6, 24, 120, 720];
    
    println!("Testing factorial calculations:");
    
    for (i, &n) in test_cases.iter().enumerate() {
        vm.clear_output();
        
        if let Err(e) = vm.execute_line(&format!("{} FACTORIAL . CR", n)) {
            eprintln!("Error calculating {}!: {:?}", n, e);
            continue;
        }
        
        let output = vm.get_output().trim();
        let calculated = output.parse::<i32>().unwrap_or(-1);
        
        if calculated == expected[i] {
            println!("{}! = {} ✓", n, calculated);
        } else {
            println!("{}! = {} ✗ (expected {})", n, calculated, expected[i]);
        }
    }
    
    // Test larger factorial
    println!("\nTesting larger factorial:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("7 FACTORIAL . CR") {
        eprintln!("Error calculating 7!: {:?}", e);
    } else {
        let output = vm.get_output().trim();
        println!("7! = {}", output);
    }
    
    // Test that words can be saved and reloaded
    println!("\nTesting save/load with factorial:");
    vm.clear_output();
    if let Err(e) = vm.execute_line("SAVE-WORDS") {
        eprintln!("Error saving words: {:?}", e);
    } else {
        println!("Words saved: {}", vm.get_output().trim());
    }
    
    // Reset and reload
    vm.reset();
    vm.clear_output();
    if let Err(e) = vm.execute_line("LOAD-WORDS") {
        eprintln!("Error loading words: {:?}", e);
    } else {
        println!("Words loaded: {}", vm.get_output().trim());
    }
    
    // Test factorial after reload
    vm.clear_output();
    if let Err(e) = vm.execute_line("5 FACTORIAL . CR") {
        eprintln!("Error testing loaded factorial: {:?}", e);
    } else {
        let output = vm.get_output().trim();
        println!("5! after reload = {}", output);
    }
    
    println!("\nFactorial test completed!");
}
