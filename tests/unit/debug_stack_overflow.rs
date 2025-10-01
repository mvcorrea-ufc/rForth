use rforth::core::vm::ForthVM;

fn main() {
    println!("Testing VM creation step by step...");
    
    println!("1. Testing ForthVM::new_minimal()...");
    match std::panic::catch_unwind(|| {
        let _vm = ForthVM::new_minimal();
        println!("   ✅ new_minimal() succeeded");
    }) {
        Ok(_) => println!("   ✅ new_minimal() completed successfully"),
        Err(_) => println!("   ❌ new_minimal() caused stack overflow")
    }
    
    println!("2. Testing ForthVM::new()...");
    match std::panic::catch_unwind(|| {
        let _vm = ForthVM::new();
        println!("   ✅ new() succeeded");
    }) {
        Ok(_) => println!("   ✅ new() completed successfully"),
        Err(_) => println!("   ❌ new() caused stack overflow")
    }
    
    println!("Debug complete.");
}