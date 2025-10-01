//! Test string handling primitives: TYPE, S", and improved ."
//!
//! This binary tests the basic string handling functionality that was implemented
//! to provide foundation support for TYPE and S" words.

use rforth::core::vm::ForthVM;

fn main() {
    println!("=== Testing String Handling Foundation ===\n");
    
    let mut vm = ForthVM::new_minimal();
    
    // Test 1: Basic TYPE word
    println!("1. Testing TYPE word");
    if let Err(e) = vm.execute_line("0 5 TYPE") {
        eprintln!("   ❌ Error: {:?}", e);
    } else {
        println!("   ✅ TYPE executed successfully");
        println!("   Output: {}", vm.get_output().trim());
    }
    vm.clear_output();
    
    // Test 2: S" word 
    println!("\n2. Testing S\" word");
    if let Err(e) = vm.execute_line(r#"S" hello""#) {
        eprintln!("   ❌ Error: {:?}", e);
    } else {
        println!("   ✅ S\" executed successfully");
        println!("   Stack: {:?}", vm.data_stack().as_slice());
        println!("   (Should show addr=0 and count=5)");
    }
    vm.data_stack().clear();
    
    // Test 3: Combined S" and TYPE
    println!("\n3. Testing S\" followed by TYPE");
    if let Err(e) = vm.execute_line(r#"S" hello" TYPE"#) {
        eprintln!("   ❌ Error: {:?}", e);
    } else {
        println!("   ✅ S\" TYPE executed successfully");
        println!("   Output: {}", vm.get_output().trim());
    }
    vm.clear_output();
    
    // Test 4: Improved ." word
    println!("\n4. Testing improved .\" word");
    if let Err(e) = vm.execute_line(r#".""#) {
        eprintln!("   ❌ Error: {:?}", e);
    } else {
        println!("   ✅ .\" executed successfully");
        println!("   Output: {}", vm.get_output().trim());
    }
    vm.clear_output();
    
    // Test 5: Multiple string operations
    println!("\n5. Testing multiple string operations");
    if let Err(e) = vm.execute_line(r#"." S" test" TYPE ."#) {
        eprintln!("   ❌ Error: {:?}", e);
    } else {
        println!("   ✅ Multiple string operations executed successfully");
        println!("   Output: {}", vm.get_output().trim());
    }
    
    println!("\n=== String Handling Foundation Test Complete ===");
}
