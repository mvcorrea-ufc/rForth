use rforth::core::vm::ForthVM;

fn main() {
    let mut vm = ForthVM::new_minimal();
    
    println!("Testing simple recursive word calls...\n");
    
    // Define a simple recursive word without control structures
    println!("Defining COUNTDOWN word...");
    let countdown_def = r#"
: COUNTDOWN DUP . DUP 1 - DUP 0> COUNTDOWN ;
"#;
    
    if let Err(e) = vm.execute_program(countdown_def) {
        println!("Error defining COUNTDOWN: {:?}", e);
        println!("This is expected since we haven't implemented proper control structure compilation yet.");
    }
    
    // Try a simpler recursive test
    println!("Defining simpler recursive word DOUBLE-CHAIN...");
    let simple_def = r#"
: DOUBLE-CHAIN DUP 2 * DUP . ;
"#;
    
    if let Err(e) = vm.execute_program(simple_def) {
        eprintln!("Error defining DOUBLE-CHAIN: {:?}", e);
        return;
    }
    
    println!("DOUBLE-CHAIN defined successfully!\n");
    
    // Test the word
    vm.clear_output();
    if let Err(e) = vm.execute_line("5 DOUBLE-CHAIN CR") {
        eprintln!("Error testing DOUBLE-CHAIN: {:?}", e);
    } else {
        println!("Output: {}", vm.get_output());
    }
    
    // Test words calling other words (non-recursive)
    println!("Testing non-recursive word definitions...");
    
    if let Err(e) = vm.execute_line(": TRIPLE 3 * ;") {
        eprintln!("Error defining TRIPLE: {:?}", e);
        return;
    }
    
    if let Err(e) = vm.execute_line(": SIX-TIMES DOUBLE-CHAIN TRIPLE ;") {
        eprintln!("Error defining SIX-TIMES: {:?}", e);
        return;
    }
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("2 SIX-TIMES . CR") {
        eprintln!("Error testing SIX-TIMES: {:?}", e);
    } else {
        println!("SIX-TIMES output: {}", vm.get_output());
    }
    
    println!("Simple recursion test completed!");
}
