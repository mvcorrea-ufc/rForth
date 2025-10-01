use rforth::core::vm::ForthVM;

fn main() {
    let mut vm = ForthVM::new_minimal();
    
    println!("Debugging ABS function...\n");
    
    // Define the ABS function
    if let Err(e) = vm.execute_line(": ABS DUP 0< IF NEGATE THEN ;") {
        eprintln!("Error defining ABS: {:?}", e);
        return;
    }
    println!("ABS function defined");
    
    // Test step by step with positive number
    println!("\n1. Testing with positive number 42:");
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("42 DUP") {
        eprintln!("Error with DUP: {:?}", e);
        return;
    }
    println!("   After 42 DUP: stack = {:?}", vm.data_stack().as_slice());
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("0<") {
        eprintln!("Error with 0<: {:?}", e);
        return;
    }
    println!("   After 0<: stack = {:?}", vm.data_stack().as_slice());
    
    // Clear stack and test full ABS with positive
    let _ = vm.execute_line("CLEAR");
    vm.clear_output();
    if let Err(e) = vm.execute_line("42 ABS") {
        eprintln!("Error with 42 ABS: {:?}", e);
        return;
    }
    println!("   42 ABS result: stack = {:?}", vm.data_stack().as_slice());
    
    // Test step by step with negative number
    let _ = vm.execute_line("CLEAR");
    println!("\n2. Testing with negative number -42:");
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("-42 DUP") {
        eprintln!("Error with DUP: {:?}", e);
        return;
    }
    println!("   After -42 DUP: stack = {:?}", vm.data_stack().as_slice());
    
    vm.clear_output();
    if let Err(e) = vm.execute_line("0<") {
        eprintln!("Error with 0<: {:?}", e);
        return;
    }
    println!("   After 0<: stack = {:?}", vm.data_stack().as_slice());
    
    // Clear stack and test full ABS with negative
    let _ = vm.execute_line("CLEAR");
    vm.clear_output();
    if let Err(e) = vm.execute_line("-42 ABS") {
        eprintln!("Error with -42 ABS: {:?}", e);
        return;
    }
    println!("   -42 ABS result: stack = {:?}", vm.data_stack().as_slice());
    
    // Test 0< function separately
    println!("\n3. Testing 0< function separately:");
    
    let _ = vm.execute_line("CLEAR");
    vm.clear_output();
    if let Err(e) = vm.execute_line("42 0<") {
        eprintln!("Error with 42 0<: {:?}", e);
        return;
    }
    println!("   42 0< result: stack = {:?}", vm.data_stack().as_slice());
    
    let _ = vm.execute_line("CLEAR");
    vm.clear_output();
    if let Err(e) = vm.execute_line("-42 0<") {
        eprintln!("Error with -42 0<: {:?}", e);
        return;
    }
    println!("   -42 0< result: stack = {:?}", vm.data_stack().as_slice());
    
    // Test IF/THEN separately
    println!("\n4. Testing IF/THEN logic:");
    
    let _ = vm.execute_line("CLEAR");
    vm.clear_output();
    if let Err(e) = vm.execute_line("-1 IF 999 THEN") {
        eprintln!("Error with -1 IF: {:?}", e);
        return;
    }
    println!("   -1 IF 999 THEN result: stack = {:?}", vm.data_stack().as_slice());
    
    let _ = vm.execute_line("CLEAR");
    vm.clear_output();
    if let Err(e) = vm.execute_line("0 IF 999 THEN") {
        eprintln!("Error with 0 IF: {:?}", e);
        return;
    }
    println!("   0 IF 999 THEN result: stack = {:?}", vm.data_stack().as_slice());
}
