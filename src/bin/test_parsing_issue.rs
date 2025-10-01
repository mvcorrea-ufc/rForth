//! Test script to debug the parsing issue with multiple spaces

use rforth::core::vm::ForthVM;
use rforth::core::primitives::init_primitives;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing parsing with multiple spaces between tokens...\n");
    
    let mut vm = ForthVM::new_minimal();
    init_primitives(&mut vm)?;
    
    // Test case 1: Normal spacing
    println!("Test 1: Normal spacing");
    println!("Input: '5 5 + .'");
    
    match vm.execute_line("5 5 + .") {
        Ok(_) => {
            println!("✓ Success! Output: {}", vm.get_output());
            vm.clear_output();
        }
        Err(e) => {
            println!("✗ Error: {:?}", e);
        }
    }
    
    // Test case 2: Multiple spaces (user's reported issue)
    println!("\nTest 2: Multiple spaces");
    println!("Input: '5 5        + .'");
    
    match vm.execute_line("5 5        + .") {
        Ok(_) => {
            println!("✓ Success! Output: {}", vm.get_output());
            vm.clear_output();
        }
        Err(e) => {
            println!("✗ Error: {:?}", e);
        }
    }
    
    // Test case 3: Mixed spacing patterns
    println!("\nTest 3: Mixed spacing patterns");
    println!("Input: '  5    5       +    .'");
    
    match vm.execute_line("  5    5       +    .") {
        Ok(_) => {
            println!("✓ Success! Output: {}", vm.get_output());
            vm.clear_output();
        }
        Err(e) => {
            println!("✗ Error: {:?}", e);
        }
    }
    
    // Test case 4: Tab characters
    println!("\nTest 4: Tab characters");
    println!("Input: '5\\t5\\t+\\t.'");
    
    match vm.execute_line("5\t5\t+\t.") {
        Ok(_) => {
            println!("✓ Success! Output: {}", vm.get_output());
            vm.clear_output();
        }
        Err(e) => {
            println!("✗ Error: {:?}", e);
        }
    }
    
    // Test case 5: Direct parser testing
    println!("\nTest 5: Direct parser testing");
    use rforth::core::parser::Parser;
    
    let mut parser = Parser::new();
    
    let test_inputs = [
        "5 5 + .",
        "5 5        + .",
        "  5    5       +    .",
        "5\t5\t+\t.",
    ];
    
    for (i, input) in test_inputs.iter().enumerate() {
        println!("Parser test {}: '{}'", i + 1, input.replace('\t', "\\t"));
        match parser.parse_line(input) {
            Ok(elements) => {
                println!("  ✓ Parsed {} elements:", elements.len());
                for (j, element) in elements.iter().enumerate() {
                    println!("    {}: {:?}", j, element);
                }
            }
            Err(e) => {
                println!("  ✗ Parser error: {:?}", e);
            }
        }
    }
    
    println!("\n=== Test Complete ===");
    Ok(())
}