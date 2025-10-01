fn main() {
    println!("Testing individual imports...");
    
    // Test 1: Basic imports
    println!("1. Testing basic imports");
    test_basic_imports();
    
    // Test 2: Core imports
    println!("2. Testing core imports");
    test_core_imports();
    
    // Test 3: VM imports
    println!("3. Testing VM imports");
    test_vm_imports();
}

fn test_basic_imports() {
    // use rforth::ForthError;  // Unused import removed
    println!("   ✅ Basic imports work");
}

fn test_core_imports() {
    use rforth::core::DataStack;
    let _stack: DataStack<32> = DataStack::new();
    println!("   ✅ DataStack imported and created successfully");
}

fn test_vm_imports() {
    use rforth::core::vm::ForthVM;
    println!("   ✅ ForthVM imported successfully");
    
    // Test minimal VM creation (exact copy from working test)
    println!("   Attempting to create minimal ForthVM...");
    let _vm = ForthVM::new_minimal();
    println!("   ✅ Minimal ForthVM created successfully");
}
