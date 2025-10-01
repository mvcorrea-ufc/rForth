use rforth::core::{DataStack, ReturnStack, Dictionary, Parser};
use rforth::core::vm::{ForthCompiler, CompilationState};
use heapless::{String, Vec};

fn main() {
    println!("=== Debugging VM Initialization ===");
    
    // Test each component individually to isolate the issue
    
    println!("1. Testing DataStack creation...");
    let data_stack = DataStack::new();
    println!("   ✅ DataStack created successfully");
    
    println!("2. Testing ReturnStack creation...");
    let return_stack = ReturnStack::new();
    println!("   ✅ ReturnStack created successfully");
    
    println!("3. Testing Dictionary creation...");
    let dictionary = Dictionary::new();
    println!("   ✅ Dictionary created successfully");
    
    println!("4. Testing Parser creation...");
    let parser = Parser::new();
    println!("   ✅ Parser created successfully");
    
    println!("5. Testing ForthCompiler creation...");
    let compiler = ForthCompiler::new();
    println!("   ✅ ForthCompiler created successfully");
    
    println!("6. Testing output buffer creation...");
    let output_buffer: String<512> = String::new();
    println!("   ✅ Output buffer created successfully");
    
    println!("7. Testing Vec creation...");
    let word_stack: Vec<String<32>, 32> = Vec::new();
    println!("   ✅ Vec created successfully");
    
    println!("8. Testing complete struct creation (without init_primitives)...");
    
    #[allow(dead_code)]
    struct MinimalForthVM {
        data_stack: DataStack,
        return_stack: ReturnStack,
        dictionary: Dictionary,
        parser: Parser,
        compiler: ForthCompiler,
        output_buffer: String<512>,
        current_word: Option<String<32>>,
        running: bool,
        compilation_state: CompilationState,
        compiling_word: Option<(String<32>, Vec<rforth::core::vm::CompileInstruction, 128>)>,
        word_compile_control_stack: Vec<rforth::core::vm::CompileControlBlock, 32>,
    }
    
    let minimal_vm = MinimalForthVM {
        data_stack,
        return_stack,
        dictionary,
        parser,
        compiler,
        output_buffer,
        current_word: None,
        running: true,
        compilation_state: CompilationState::Interpreting,
        compiling_word: None,
        word_compile_control_stack: Vec::new(),
    };
    
    println!("   ✅ Minimal VM struct created successfully");
    
    println!("9. Testing primitive initialization isolation...");
    
    // Try to add a single primitive to see if that's the issue
    // We'll need to create a mutable dictionary
    let mut test_dict = Dictionary::new();
    
    // Test adding a simple primitive without calling init_primitives
    println!("   Testing single primitive addition...");
    
    fn test_primitive(_vm: &mut dyn rforth::interfaces::VmInterface) -> Result<(), rforth::ForthError> {
        Ok(())
    }
    
    match test_dict.add_primitive("TEST", test_primitive, false) {
        Ok(_) => println!("   ✅ Single primitive added successfully"),
        Err(e) => println!("   ❌ Single primitive addition failed: {:?}", e),
    }
    
    println!("\n=== VM Component Initialization Analysis Complete ===");
    println!("Issue likely in init_primitives function or dictionary/primitive interaction");
}
