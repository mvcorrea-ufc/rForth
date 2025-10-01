use rforth::core::{DataStack, ReturnStack, Dictionary, Parser};
use rforth::core::vm::{ForthCompiler, CompilationState};
use heapless::{String, Vec};

fn main() {
    println!("Testing VM creation step by step...");
    
    println!("1. Creating individual components...");
    let data_stack: DataStack = DataStack::new();
    println!("   ✅ DataStack created");
    
    let return_stack: ReturnStack = ReturnStack::new();
    println!("   ✅ ReturnStack created");
    
    let dictionary = Dictionary::new();
    println!("   ✅ Dictionary created");
    
    let parser = Parser::new();
    println!("   ✅ Parser created");
    
    let compiler = ForthCompiler::new();
    println!("   ✅ ForthCompiler created");
    
    let output_buffer: String<512> = String::new();
    println!("   ✅ Output buffer created");
    
    let current_word: Option<String<32>> = None;
    println!("   ✅ Current word option created");
    
    let running = true;
    println!("   ✅ Running flag created");
    
    let compilation_state = CompilationState::Interpreting;
    println!("   ✅ Compilation state created");
    
    let compiling_word: Option<(String<32>, Vec<rforth::core::vm::instruction::Instruction, 128>)> = None;
    println!("   ✅ Compiling word option created");
    
    let word_compile_control_stack: Vec<rforth::core::vm::instruction::CompileControlBlock, 32> = Vec::new();
    println!("   ✅ Word compile control stack created");
    
    println!("2. Now attempting to create struct...");
    
    // This should be equivalent to new_minimal() but done step by step
    use rforth::core::vm::machine::ForthVM;
    
    // Create manually instead of using constructor
    println!("   Creating struct manually...");
    
    // We can't access the private fields, so let's just test new_minimal again
    println!("   Testing new_minimal...");
    let _vm = ForthVM::new_minimal();
    println!("   ✅ VM created successfully!");
}
