use rforth::core::vm::ForthVM;

fn main() {
    println!("Testing minimal primitives loading...");
    
    let mut vm = ForthVM::new_minimal();
    
    println!("1. VM created successfully");
    
    // Try adding just one primitive manually
    match vm.dictionary().add_primitive("DUP", rforth::core::primitives::dup, false) {
        Ok(_) => println!("2. ✅ Successfully added DUP primitive"),
        Err(e) => println!("2. ❌ Failed to add DUP: {:?}", e)
    }
    
    // Test it
    match vm.execute_line("42 DUP") {
        Ok(_) => println!("3. ✅ Successfully executed '42 DUP'"),
        Err(e) => println!("3. ❌ Failed to execute: {:?}", e)
    }
    
    println!("Testing complete");
}