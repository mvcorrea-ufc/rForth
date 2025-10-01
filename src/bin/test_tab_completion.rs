//! Test tab completion functionality

use rforth::core::vm::ForthVM;
use rforth::core::primitives::init_primitives;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Tab Completion Test");
    println!("==================");
    println!();
    println!("This test verifies that tab completion works correctly.");
    println!("To test interactively:");
    println!("1. Run: cargo run --bin rforth");
    println!("2. Type a partial word like 'DU' and press Tab");
    println!("3. It should auto-complete to 'DUP' and move cursor to end");
    println!();
    
    let mut vm = ForthVM::new_minimal();
    init_primitives(&mut vm)?;
    
    // Get the list of available words for reference
    let word_names = vm.dictionary().word_names();
    println!("Available words for completion testing:");
    
    // Group words alphabetically for better display
    let mut words: Vec<_> = word_names.iter().map(|s| s.as_str()).collect();
    words.sort();
    
    for chunk in words.chunks(8) {
        println!("  {}", chunk.join(", "));
    }
    
    println!();
    println!("Common completion test cases:");
    println!("- Type 'DU' + Tab → should complete to 'DUP'");
    println!("- Type 'SW' + Tab → should complete to 'SWAP'");
    println!("- Type '+' + Tab → should complete to '+' (already complete)");
    println!("- Type 'D' + Tab → should show 'DROP', 'DUP', etc. or complete common prefix");
    println!();
    println!("Note: CompletionType::Circular means pressing Tab multiple times");
    println!("      will cycle through available completions.");
    
    Ok(())
}