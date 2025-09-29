//! rForth - Main executable entry point
//!
//! Provides a REPL (Read-Eval-Print Loop) interface for interactive Forth programming
//! and supports file input for batch processing.

use rforth::core::vm::ForthVM;
use rforth::hal::{init_hal, PlatformHAL};

#[cfg(feature = "std")]
use std::env;
#[cfg(feature = "std")]
use std::fs;

/// Main entry point
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("rForth v{}", rforth::VERSION);
    println!("{}", rforth::build_info());
    
    // Initialize hardware abstraction layer
    let mut hal = init_hal();
    hal.init().map_err(|e| format!("HAL initialization failed: {:?}", e))?;
    
    println!("Platform: {}", hal.platform_name());
    println!("Clock: {} MHz", hal.clock_frequency() / 1_000_000);
    println!("Memory: {} KB", hal.available_memory() / 1024);
    println!("Cores: {}", hal.core_count());
    println!();

    // Create Forth VM and initialize primitives
    let mut vm = ForthVM::new_minimal();
    rforth::core::primitives::init_primitives(&mut vm)
        .map_err(|e| format!("Failed to initialize primitives: {:?}", e))?;

    // Check for command line arguments
    #[cfg(feature = "std")]
    {
        let args: Vec<String> = env::args().collect();
        
        if args.len() > 1 {
            match args[1].as_str() {
                "-f" | "--file" => {
                    if args.len() > 2 {
                        return run_file(&mut vm, &args[2]);
                    } else {
                        eprintln!("Error: No file specified");
                        return Ok(());
                    }
                }
                "-h" | "--help" => {
                    print_help();
                    return Ok(());
                }
                "-v" | "--version" => {
                    println!("rForth version {}", rforth::VERSION);
                    return Ok(());
                }
                _ => {
                    // Treat as file name
                    return run_file(&mut vm, &args[1]);
                }
            }
        }
    }

    // Start interactive REPL
    run_repl(&mut vm, hal.as_ref())
}

/// Run interactive REPL
fn run_repl(vm: &mut ForthVM, hal: &dyn PlatformHAL) -> Result<(), Box<dyn std::error::Error>> {
    println!("rForth Interactive REPL");
    println!("Type 'BYE' to exit, 'WORDS' to list available words");
    println!("Type 'HELP' for basic commands");
    println!();

    while vm.is_running() {
        // Flush any pending output
        if !vm.get_output().is_empty() {
            hal.print(vm.get_output());
            vm.clear_output();
        }

        // Read input line
        if let Some(input) = hal.read_line() {
            let line = input.trim();
            
            // Skip empty lines
            if line.is_empty() {
                continue;
            }

            // Handle special REPL commands
            match line.to_uppercase().as_str() {
                "HELP" => {
                    print_repl_help();
                    continue;
                }
                "STACK" => {
                    print_stack_contents(vm);
                    continue;
                }
                "RESET" => {
                    vm.reset();
                    println!("System reset.");
                    continue;
                }
                "INFO" => {
                    print_system_info(vm);
                    continue;
                }
                _ => {}
            }

            // Execute Forth code
            match vm.execute_line(line) {
                Ok(_) => {
                    // Print any output generated
                    if !vm.get_output().is_empty() {
                        hal.print(vm.get_output());
                        vm.clear_output();
                    }
                    // Show "ok" if in interpreting mode and no errors
                    println!(" ok");
                }
                Err(e) => {
                    eprintln!("Error: {:?}", e);
                    // Clear any partial output on error
                    vm.clear_output();
                }
            }
        } else {
            // EOF or read error
            break;
        }
    }

    println!("Goodbye!");
    Ok(())
}

/// Run Forth code from a file
#[cfg(feature = "std")]
fn run_file(vm: &mut ForthVM, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
    println!("Loading Forth file: {}", filename);
    
    let content = fs::read_to_string(filename)
        .map_err(|e| format!("Failed to read file '{}': {}", filename, e))?;

    match vm.execute_program(&content) {
        Ok(_) => {
            // Force flush of any pending output
            vm.flush_output();
            // Print any output generated
            if !vm.get_output().is_empty() {
                print!("{}", vm.get_output());
                vm.clear_output();
            }
            println!("File executed successfully.");
        }
        Err(e) => {
            eprintln!("Error executing file: {:?}", e);
            if let Some(word) = vm.current_word() {
                eprintln!("In word: {}", word);
            }
        }
    }

    Ok(())
}

/// Print help information
fn print_help() {
    println!("rForth - Rust implementation of Forth programming language");
    println!();
    println!("USAGE:");
    println!("    rforth [OPTIONS] [FILE]");
    println!();
    println!("OPTIONS:");
    println!("    -f, --file <FILE>    Execute Forth code from file");
    println!("    -h, --help           Show this help message");
    println!("    -v, --version        Show version information");
    println!();
    println!("EXAMPLES:");
    println!("    rforth                   Start interactive REPL");
    println!("    rforth program.forth     Execute program.forth");
    println!("    rforth -f test.forth     Execute test.forth");
}

/// Print REPL help
fn print_repl_help() {
    println!("rForth REPL Commands:");
    println!("  HELP    - Show this help");
    println!("  STACK   - Show current stack contents");
    println!("  RESET   - Reset the Forth system");
    println!("  INFO    - Show system information");
    println!("  BYE     - Exit rForth");
    println!("  WORDS   - List all available words");
    println!();
    println!("Basic Forth Operations:");
    println!("  42        - Push number 42 onto stack");
    println!("  DUP       - Duplicate top of stack");
    println!("  SWAP      - Swap top two stack items");
    println!("  +         - Add top two numbers");
    println!("  .         - Print and remove top of stack");
    println!();
    println!("Example: 5 3 + .  (pushes 5, pushes 3, adds them, prints result)");
}

/// Print current stack contents
fn print_stack_contents(vm: &ForthVM) {
    let stack = vm.stack_contents();
    if stack.is_empty() {
        println!("Stack: <empty>");
    } else {
        print!("Stack: [");
        for (i, value) in stack.iter().enumerate() {
            if i > 0 {
                print!(", ");
            }
            print!("{}", value);
        }
        println!("] <- top");
    }
}

/// Print system information
fn print_system_info(vm: &ForthVM) {
    let info = vm.system_info();
    println!("System Information:");
    println!("  Data stack depth: {}", info.stack_depth);
    println!("  Return stack depth: {}", info.return_stack_depth);
    println!("  Dictionary words: {}", info.dictionary_size);
    println!("  Compilation state: {:?}", info.compilation_state);
    println!("  Running: {}", info.running);
}

#[cfg(not(feature = "std"))]
fn main() {
    // For embedded targets without std
    panic!("Embedded main not yet implemented");
}
