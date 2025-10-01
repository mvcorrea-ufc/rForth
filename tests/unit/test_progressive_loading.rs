use rforth::core::vm::ForthVM;
use rforth::core::primitives::{
    init_stack_primitives, 
    init_arithmetic_primitives, 
    init_logical_bitwise_primitives,
    init_comparison_primitives,
    init_io_primitives,
    init_definition_primitives,
    init_system_primitives
};

fn main() {
    println!("Testing fine-grained progressive primitive loading...");
    
    // Test minimal VM creation
    println!("1. Creating minimal VM...");
    let mut vm = ForthVM::new_minimal();
    println!("   ✅ Minimal VM created successfully");
    
    // Test stack primitives (7 primitives)
    println!("2. Loading stack primitives...");
    match init_stack_primitives(&mut vm) {
        Ok(_) => {
            println!("   ✅ Stack primitives loaded ({})", vm.dictionary().len());
        },
        Err(e) => {
            println!("   ❌ Stack primitives failed: {:?}", e);
            return;
        }
    }
    
    // Test arithmetic primitives (14 primitives)
    println!("3. Loading arithmetic primitives...");
    match init_arithmetic_primitives(&mut vm) {
        Ok(_) => {
            println!("   ✅ Arithmetic primitives loaded ({})", vm.dictionary().len());
        },
        Err(e) => {
            println!("   ❌ Arithmetic primitives failed: {:?}", e);
            println!("   Current dictionary size: {}", vm.dictionary().len());
            return;
        }
    }
    
    // Test logical/bitwise primitives (6 primitives)
    println!("4. Loading logical/bitwise primitives...");
    match init_logical_bitwise_primitives(&mut vm) {
        Ok(_) => {
            println!("   ✅ Logical/bitwise primitives loaded ({})", vm.dictionary().len());
        },
        Err(e) => {
            println!("   ❌ Logical/bitwise primitives failed: {:?}", e);
            println!("   Current dictionary size: {}", vm.dictionary().len());
            return;
        }
    }
    
    // Test comparison primitives (10 primitives)
    println!("5. Loading comparison primitives...");
    match init_comparison_primitives(&mut vm) {
        Ok(_) => {
            println!("   ✅ Comparison primitives loaded ({})", vm.dictionary().len());
        },
        Err(e) => {
            println!("   ❌ Comparison primitives failed: {:?}", e);
            println!("   Current dictionary size: {}", vm.dictionary().len());
            return;
        }
    }
    
    // Test I/O primitives (9 primitives)
    println!("6. Loading I/O primitives...");
    match init_io_primitives(&mut vm) {
        Ok(_) => {
            println!("   ✅ I/O primitives loaded ({})", vm.dictionary().len());
        },
        Err(e) => {
            println!("   ❌ I/O primitives failed: {:?}", e);
            println!("   Current dictionary size: {}", vm.dictionary().len());
            return;
        }
    }
    
    // Test definition primitives (2 primitives)
    println!("7. Loading definition primitives...");
    match init_definition_primitives(&mut vm) {
        Ok(_) => {
            println!("   ✅ Definition primitives loaded ({})", vm.dictionary().len());
        },
        Err(e) => {
            println!("   ❌ Definition primitives failed: {:?}", e);
            println!("   Current dictionary size: {}", vm.dictionary().len());
            return;
        }
    }
    
    // Test system primitives (6 primitives)
    println!("8. Loading system primitives...");
    match init_system_primitives(&mut vm) {
        Ok(_) => {
            println!("   ✅ System primitives loaded ({})", vm.dictionary().len());
        },
        Err(e) => {
            println!("   ❌ System primitives failed: {:?}", e);
            println!("   Current dictionary size: {}", vm.dictionary().len());
            return;
        }
    }
    
    // Test basic functionality
    println!("9. Testing basic functionality...");
    vm.clear_output();
    match vm.execute_line("1 2 + .") {
        Ok(_) => {
            println!("   ✅ Basic arithmetic test: {}", vm.get_output().trim());
        },
        Err(e) => {
            println!("   ❌ Basic test failed: {:?}", e);
        }
    }
    
    println!("\nProgressive loading test complete!");
    println!("Final dictionary size: {}", vm.dictionary().len());
    println!("Expected total primitives: 7+14+6+10+9+2+6 = 54");
}