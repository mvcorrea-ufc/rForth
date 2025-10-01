use rforth::core::vm::ForthVM;

fn main() {
    println!("Debug: Testing problematic case");
    
    let mut vm = ForthVM::new_minimal();
    
    // Test the failing case from the issue description
    println!("Executing: 1 IF 0 IF 1000 ELSE 1100 THEN 1200 THEN");
    match vm.execute_line("1 IF 0 IF 1000 ELSE 1100 THEN 1200 THEN") {
        Ok(()) => {
            println!("Success! Stack: {:?}", vm.stack_contents());
            vm.flush_output();
            println!("Output: {}", vm.get_output());
        }
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }
}
