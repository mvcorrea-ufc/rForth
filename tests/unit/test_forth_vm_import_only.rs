// Just import ForthVM but don't call any methods
use rforth::core::vm::ForthVM;

fn main() {
    println!("Testing ForthVM import only...");
    
    // Don't call new() - just verify the type can be imported and used in type signatures
    let _f: fn() -> ForthVM = ForthVM::new_minimal;
    
    println!("✅ ForthVM imported and type signatures work");
    
    // Now try to create an instance
    println!("Creating ForthVM instance...");
    let _vm = ForthVM::new_minimal();
    println!("✅ ForthVM created successfully!");
}
