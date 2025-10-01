use rforth::core::vm::ForthVM;
use rforth::core::primitives::init_primitives;

fn main() {
    println!("=== Testing DeferredCall Issue ===");
    
    let mut vm = ForthVM::new_minimal();
    init_primitives(&mut vm).expect("Failed to initialize primitives");
    
    println!("Step 1: Define HELPER word");
    match vm.execute_line(": HELPER 3 * ;") {
        Ok(()) => println!("   ✅ HELPER defined successfully"),
        Err(e) => {
            println!("   ❌ HELPER definition failed: {:?}", e);
            return;
        }
    }
    
    println!("Step 2: Test HELPER directly");
    vm.execute_line("CLEAR").unwrap();
    match vm.execute_line("5 HELPER") {
        Ok(()) => {
            let stack = vm.data_stack().as_slice();
            println!("   ✅ HELPER works: 5 HELPER = {:?} (expected [15])", stack);
        }
        Err(e) => {
            println!("   ❌ HELPER direct call failed: {:?}", e);
            return;
        }
    }
    
    println!("Step 3: Define CALLER word (with DeferredCall to HELPER)");
    match vm.execute_line(": CALLER HELPER 2 + ;") {
        Ok(()) => println!("   ✅ CALLER defined successfully"),
        Err(e) => {
            println!("   ❌ CALLER definition failed: {:?}", e);
            return;
        }
    }
    
    println!("Step 4: Check what's in CALLER's compiled code");
    if let Some((index, entry)) = vm.dictionary().lookup("CALLER") {
        println!("   🔍 Found CALLER at index {}: {:?}", index, entry);
    }
    
    println!("Step 4b: Check what dictionary entries 7 and 9 are:");
    if let Some(name7) = vm.dictionary().get_word_name(7) {
        println!("   🔍 Entry 7 name: {}", name7);
    }
    if let Some(name9) = vm.dictionary().get_word_name(9) {
        println!("   🔍 Entry 9 name: {}", name9);
    }
    
    println!("Step 5: Test CALLER (5 CALLER should give 5*3+2=17)");
    vm.execute_line("CLEAR").unwrap();
    match vm.execute_line("5 CALLER") {
        Ok(()) => {
            let stack = vm.data_stack().as_slice();
            println!("   ✅ CALLER works: 5 CALLER = {:?} (expected [17])", stack);
        }
        Err(e) => {
            println!("   ❌ CALLER failed: {:?}", e);
            
            // Debug: Check what's in the dictionary
            println!("   🔍 Dictionary lookup for HELPER:");
            if let Some((index, entry)) = vm.dictionary().lookup("HELPER") {
                println!("       Found HELPER at index {}: {:?}", index, entry);
            } else {
                println!("       HELPER not found in dictionary!");
            }
            
            println!("   🔍 Stack state: {:?}", vm.data_stack().as_slice());
        }
    }
}