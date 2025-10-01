//! Quick test of control flow implementation

use rforth::core::vm::ForthVM;

fn main() {
    println!("Testing rForth Control Flow...");
    
    let mut vm = ForthVM::new_minimal();
    
    // Test 1: Simple IF true
    println!("\nTest 1: Simple IF true (1 IF 42 THEN)");
    vm.execute_line("1 IF 42 THEN").unwrap();
    println!("Stack: {:?}", vm.stack_contents());
    
    // Test 2: Simple IF false
    vm.execute_line("CLEAR").unwrap();
    println!("\nTest 2: Simple IF false (0 IF 42 THEN)");
    vm.execute_line("0 IF 42 THEN").unwrap();
    println!("Stack: {:?}", vm.stack_contents());
    
    // Test 3: IF-ELSE true
    vm.execute_line("CLEAR").unwrap();
    println!("\nTest 3: IF-ELSE true (1 IF 100 ELSE 200 THEN)");
    vm.execute_line("1 IF 100 ELSE 200 THEN").unwrap();
    println!("Stack: {:?}", vm.stack_contents());
    
    // Test 4: IF-ELSE false
    vm.execute_line("CLEAR").unwrap();
    println!("\nTest 4: IF-ELSE false (0 IF 100 ELSE 200 THEN)");
    vm.execute_line("0 IF 100 ELSE 200 THEN").unwrap();
    println!("Stack: {:?}", vm.stack_contents());
    
    // Test 5: Nested IF
    vm.execute_line("CLEAR").unwrap();
    println!("\nTest 5: Nested IF (1 IF 1 IF 300 THEN THEN)");
    vm.execute_line("1 IF 1 IF 300 THEN THEN").unwrap();
    println!("Stack: {:?}", vm.stack_contents());
    
    // Test 6: Nested IF with outer false
    vm.execute_line("CLEAR").unwrap();
    println!("\nTest 6: Nested IF outer false (0 IF 1 IF 300 THEN THEN)");
    vm.execute_line("0 IF 1 IF 300 THEN THEN").unwrap();
    println!("Stack: {:?}", vm.stack_contents());
    
    // Test 7: Arithmetic with IF
    vm.execute_line("CLEAR").unwrap();
    println!("\nTest 7: Arithmetic with IF (5 3 > IF 999 THEN)");
    vm.execute_line("5 3 > IF 999 THEN").unwrap();
    println!("Stack: {:?}", vm.stack_contents());
    
    println!("\n✅ Control flow tests completed!");
}
