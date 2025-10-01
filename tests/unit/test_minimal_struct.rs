use rforth::core::{DataStack, ReturnStack, Dictionary, Parser};
use rforth::core::vm::{ForthCompiler, CompilationState};
use heapless::{String, Vec};

// Create a struct exactly like ForthVM to find the problematic field
struct TestVM {
    data_stack: DataStack,
    return_stack: ReturnStack,
    dictionary: Dictionary,
    parser: Parser,
    compiler: ForthCompiler,
    output_buffer: String<512>,
    current_word: Option<String<32>>,
    running: bool,
    compilation_state: CompilationState,
    compiling_word: Option<(String<32>, Vec<rforth::core::vm::instruction::Instruction, 128>)>,
    word_compile_control_stack: Vec<rforth::core::vm::instruction::CompileControlBlock, 32>,
}

impl TestVM {
    fn new() -> Self {
        Self {
            data_stack: DataStack::new(),
            return_stack: ReturnStack::new(),
            dictionary: Dictionary::new(),
            parser: Parser::new(),
            compiler: ForthCompiler::new(),
            output_buffer: String::new(),
            current_word: None,
            running: true,
            compilation_state: CompilationState::Interpreting,
            compiling_word: None,
            word_compile_control_stack: Vec::new(),
        }
    }
}

fn main() {
    println!("Testing minimal struct creation...");
    
    println!("Creating TestVM...");
    let _vm = TestVM::new();
    println!("✅ TestVM created successfully!");
    
    println!("All tests passed!");
}
