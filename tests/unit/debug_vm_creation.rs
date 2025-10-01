use rforth::core::{DataStack, ReturnStack, Dictionary, Parser};
use rforth::core::vm::{ForthCompiler};

fn main() {
    println!("Testing individual VM components...");
    
    println!("1. Creating DataStack...");
    let _data_stack: DataStack = DataStack::new();
    println!("   ✅ DataStack created");
    
    println!("2. Creating ReturnStack...");
    let _return_stack: ReturnStack = ReturnStack::new();
    println!("   ✅ ReturnStack created");
    
    println!("3. Creating Dictionary...");
    let _dictionary = Dictionary::new();
    println!("   ✅ Dictionary created");
    
    println!("4. Creating Parser...");
    let _parser = Parser::new();
    println!("   ✅ Parser created");
    
    println!("5. Creating ForthCompiler...");
    let _compiler = ForthCompiler::new();
    println!("   ✅ ForthCompiler created");
    
    println!("All individual components created successfully!");
}
