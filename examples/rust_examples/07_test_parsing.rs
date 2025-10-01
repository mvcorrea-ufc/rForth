//! Test script to debug the parsing issue with multiple spaces

use rforth::core::vm::ForthVM;
use rforth::core::primitives::init_primitives;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing parsing with multiple spaces...");
    
    let mut vm = ForthVM::new_minimal();
    init_primitives(&mut vm)?;
    
    // Test the exact input that's causing issues
    println!("Testing: '5 5        + .'");
    
    match vm.execute_line("5 5        + .") {
        Ok(_) => {
            println!("Success! Output: {}", vm.get_output());
        }
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }
    
    // Test a simpler case  
    println!("\nTesting: '5    5 +'");
    
    match vm.execute_line("5    5 +") {
        Ok(_) => {
            println!("Success! Stack should have 10");
            let stack = vm.stack_contents();
            println!("Stack: {:?}", stack);
        }
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }
    
    Ok(())
}