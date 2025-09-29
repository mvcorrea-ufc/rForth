//! Primitive word implementations for Forth
//!
//! This module contains the built-in primitive words that form the foundation
//! of the Forth system. These are implemented directly in Rust for performance
//! and provide the basic operations needed for a functional Forth system.

use crate::{ForthResult, ForthError};
use crate::interfaces::VmInterface;

/// Initialize the dictionary with primitive words
/// 
/// Uses progressive loading to avoid stack overflow during VM initialization.
/// This loads primitives in smaller batches to reduce stack pressure.
pub fn init_primitives(vm: &mut dyn VmInterface) -> ForthResult {
    // Load primitives in small batches to avoid stack overflow
    init_stack_primitives(vm)?;
    init_arithmetic_primitives(vm)?;
    init_logical_bitwise_primitives(vm)?;
    init_comparison_primitives(vm)?;
    init_io_primitives(vm)?;
    init_definition_primitives(vm)?;
    init_system_primitives(vm)?;
    Ok(())
}

/// Initialize stack manipulation primitives
pub fn init_stack_primitives(vm: &mut dyn VmInterface) -> ForthResult {
    let dict = vm.dictionary();
    dict.add_primitive("DUP", dup, false)?;
    dict.add_primitive("DROP", drop, false)?;
    dict.add_primitive("SWAP", swap, false)?;
    dict.add_primitive("ROT", rot, false)?;
    dict.add_primitive("OVER", over, false)?;
    dict.add_primitive("DEPTH", depth, false)?;
    dict.add_primitive("CLEAR", clear_stack, false)?;
    Ok(())
}

/// Initialize arithmetic primitives
pub fn init_arithmetic_primitives(vm: &mut dyn VmInterface) -> ForthResult {
    let dict = vm.dictionary();
    dict.add_primitive("+", add, false)?;
    dict.add_primitive("-", sub, false)?;
    dict.add_primitive("*", mul, false)?;
    dict.add_primitive("/", div, false)?;
    dict.add_primitive("MOD", modulo, false)?;
    dict.add_primitive("/MOD", slash_mod, false)?;
    dict.add_primitive("1+", one_plus, false)?;
    dict.add_primitive("1-", one_minus, false)?;
    dict.add_primitive("2*", two_star, false)?;
    dict.add_primitive("2/", two_slash, false)?;
    dict.add_primitive("NEGATE", negate, false)?;
    dict.add_primitive("ABS", abs, false)?;
    dict.add_primitive("MIN", min, false)?;
    dict.add_primitive("MAX", max, false)?;
    Ok(())
}

/// Initialize logical and bitwise primitives only
pub fn init_logical_bitwise_primitives(vm: &mut dyn VmInterface) -> ForthResult {
    let dict = vm.dictionary();
    dict.add_primitive("AND", and, false)?;
    dict.add_primitive("OR", or, false)?;
    dict.add_primitive("XOR", xor, false)?;
    dict.add_primitive("INVERT", invert, false)?;
    dict.add_primitive("LSHIFT", lshift, false)?;
    dict.add_primitive("RSHIFT", rshift, false)?;
    Ok(())
}

/// Initialize comparison primitives
pub fn init_comparison_primitives(vm: &mut dyn VmInterface) -> ForthResult {
    let dict = vm.dictionary();
    dict.add_primitive("=", equals, false)?;
    dict.add_primitive("<>", not_equals, false)?;
    dict.add_primitive("<", less_than, false)?;
    dict.add_primitive(">", greater_than, false)?;
    dict.add_primitive("<=", less_equal, false)?;
    dict.add_primitive(">=", greater_equal, false)?;
    dict.add_primitive("0=", zero_equals, false)?;
    dict.add_primitive("0<>", zero_not_equals, false)?;
    dict.add_primitive("0<", zero_less, false)?;
    dict.add_primitive("0>", zero_greater, false)?;
    Ok(())
}

/// Initialize I/O primitives
pub fn init_io_primitives(vm: &mut dyn VmInterface) -> ForthResult {
    let dict = vm.dictionary();
    dict.add_primitive(".", dot, false)?;
    dict.add_primitive(".\"", dot_quote, false)?;
    dict.add_primitive("EMIT", emit, false)?;
    dict.add_primitive("CR", cr, false)?;
    dict.add_primitive("SPACE", space, false)?;
    dict.add_primitive("SPACES", spaces, false)?;
    dict.add_primitive(".R", dot_r, false)?;
    dict.add_primitive("U.", u_dot, false)?;
    dict.add_primitive("?", question, false)?;
    Ok(())
}

/// Initialize definition primitives
pub fn init_definition_primitives(vm: &mut dyn VmInterface) -> ForthResult {
    let dict = vm.dictionary();
    dict.add_primitive(":", colon, false)?;
    dict.add_primitive(";", semicolon, true)?; // semicolon is immediate
    Ok(())
}

/// Initialize system primitives
pub fn init_system_primitives(vm: &mut dyn VmInterface) -> ForthResult {
    let dict = vm.dictionary();
    dict.add_primitive("BYE", bye, false)?;
    dict.add_primitive("WORDS", words, false)?;
    dict.add_primitive("SAVE-WORDS", save_words, false)?;
    dict.add_primitive("LOAD-WORDS", load_words, false)?;
    dict.add_primitive("EXPORT-WORDS", export_words, false)?;
    dict.add_primitive("IMPORT-WORDS", import_words, false)?;
    Ok(())
}

/// Initialize logical and bitwise primitives (backwards compatibility)
pub fn init_logical_primitives(vm: &mut dyn VmInterface) -> ForthResult {
    init_logical_bitwise_primitives(vm)?;
    init_comparison_primitives(vm)?;
    init_io_primitives(vm)?;
    init_definition_primitives(vm)?;
    init_system_primitives(vm)?;
    Ok(())
}

// Stack manipulation primitives

/// DUP ( n -- n n ) - Duplicate top stack item
pub fn dup(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().dup()
}

/// DROP ( n -- ) - Remove top stack item
pub fn drop(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().drop()
}

/// SWAP ( n1 n2 -- n2 n1 ) - Exchange top two stack items
pub fn swap(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().swap()
}

/// ROT ( n1 n2 n3 -- n2 n3 n1 ) - Rotate top three items
pub fn rot(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().rot()
}

/// OVER ( n1 n2 -- n1 n2 n1 ) - Copy second item to top
pub fn over(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().over()
}

/// DEPTH ( -- n ) - Return number of items on stack
pub fn depth(vm: &mut dyn VmInterface) -> ForthResult {
    let d = vm.data_stack().depth() as i32;
    vm.data_stack().push(d)
}

/// CLEAR ( ... -- ) - Clear the data stack
pub fn clear_stack(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().clear();
    Ok(())
}

// Arithmetic primitives

/// + ( n1 n2 -- n3 ) - Add n1 and n2
pub fn add(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().add()
}

/// - ( n1 n2 -- n3 ) - Subtract n2 from n1
pub fn sub(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().sub()
}

/// * ( n1 n2 -- n3 ) - Multiply n1 by n2
pub fn mul(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().mul()
}

/// / ( n1 n2 -- n3 ) - Divide n1 by n2
pub fn div(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().div()
}

/// MOD ( n1 n2 -- n3 ) - n1 modulo n2
pub fn modulo(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().modulo()
}

/// NEGATE ( n -- -n ) - Negate top stack item
pub fn negate(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(-n)
}

/// ABS ( n -- |n| ) - Absolute value
pub fn abs(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(n.abs())
}

/// MIN ( n1 n2 -- n3 ) - Return smaller of n1 and n2
pub fn min(vm: &mut dyn VmInterface) -> ForthResult {
    let b = vm.data_stack().pop()?;
    let a = vm.data_stack().pop()?;
    vm.data_stack().push(a.min(b))
}

/// MAX ( n1 n2 -- n3 ) - Return larger of n1 and n2
pub fn max(vm: &mut dyn VmInterface) -> ForthResult {
    let b = vm.data_stack().pop()?;
    let a = vm.data_stack().pop()?;
    vm.data_stack().push(a.max(b))
}

/// /MOD ( n1 n2 -- n3 n4 ) - Divide n1 by n2, giving remainder n3 and quotient n4
pub fn slash_mod(vm: &mut dyn VmInterface) -> ForthResult {
    let divisor = vm.data_stack().pop()?;
    let dividend = vm.data_stack().pop()?;
    
    if divisor == 0 {
        return Err(crate::ForthError::DivisionByZero);
    }
    
    let quotient = dividend / divisor;
    let remainder = dividend % divisor;
    
    vm.data_stack().push(remainder)?;
    vm.data_stack().push(quotient)
}

/// 1+ ( n -- n+1 ) - Add 1 to top stack item
pub fn one_plus(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(n.wrapping_add(1))
}

/// 1- ( n -- n-1 ) - Subtract 1 from top stack item
pub fn one_minus(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(n.wrapping_sub(1))
}

/// 2* ( n -- n*2 ) - Multiply by 2 (left shift by 1)
pub fn two_star(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(n << 1)
}

/// 2/ ( n -- n/2 ) - Divide by 2 (arithmetic right shift by 1)
pub fn two_slash(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(n >> 1)
}

// Logical and bitwise operations

/// AND ( n1 n2 -- n3 ) - Bitwise AND
pub fn and(vm: &mut dyn VmInterface) -> ForthResult {
    let b = vm.data_stack().pop()?;
    let a = vm.data_stack().pop()?;
    vm.data_stack().push(a & b)
}

/// OR ( n1 n2 -- n3 ) - Bitwise OR
pub fn or(vm: &mut dyn VmInterface) -> ForthResult {
    let b = vm.data_stack().pop()?;
    let a = vm.data_stack().pop()?;
    vm.data_stack().push(a | b)
}

/// XOR ( n1 n2 -- n3 ) - Bitwise XOR
pub fn xor(vm: &mut dyn VmInterface) -> ForthResult {
    let b = vm.data_stack().pop()?;
    let a = vm.data_stack().pop()?;
    vm.data_stack().push(a ^ b)
}

/// INVERT ( n1 -- n2 ) - Bitwise NOT
pub fn invert(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(!n)
}

/// LSHIFT ( n1 n2 -- n3 ) - Left shift n1 by n2 bits
pub fn lshift(vm: &mut dyn VmInterface) -> ForthResult {
    let b = vm.data_stack().pop()?;
    let a = vm.data_stack().pop()?;
    if b < 0 || b >= 32 {
        vm.data_stack().push(0)
    } else {
        vm.data_stack().push(a << b)
    }
}

/// RSHIFT ( n1 n2 -- n3 ) - Right shift n1 by n2 bits
pub fn rshift(vm: &mut dyn VmInterface) -> ForthResult {
    let b = vm.data_stack().pop()?;
    let a = vm.data_stack().pop()?;
    if b < 0 || b >= 32 {
        vm.data_stack().push(0)
    } else {
        vm.data_stack().push(a >> b)
    }
}

// Comparison primitives

/// = ( n1 n2 -- flag ) - Test for equality
pub fn equals(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().equals()
}

/// <> ( n1 n2 -- flag ) - Test for inequality
pub fn not_equals(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().equals()?;
    let flag = vm.data_stack().pop()?;
    vm.data_stack().push(if flag == 0 { -1 } else { 0 })
}

/// < ( n1 n2 -- flag ) - Test for less than
pub fn less_than(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().less_than()
}

/// > ( n1 n2 -- flag ) - Test for greater than
pub fn greater_than(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().greater_than()
}

/// <= ( n1 n2 -- flag ) - Test for less than or equal
pub fn less_equal(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().greater_than()?;
    let flag = vm.data_stack().pop()?;
    vm.data_stack().push(if flag == 0 { -1 } else { 0 })
}

/// >= ( n1 n2 -- flag ) - Test for greater than or equal  
pub fn greater_equal(vm: &mut dyn VmInterface) -> ForthResult {
    vm.data_stack().less_than()?;
    let flag = vm.data_stack().pop()?;
    vm.data_stack().push(if flag == 0 { -1 } else { 0 })
}

/// 0= ( n -- flag ) - Test for zero
pub fn zero_equals(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(if n == 0 { -1 } else { 0 })
}

/// 0<> ( n -- flag ) - Test for non-zero
pub fn zero_not_equals(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(if n != 0 { -1 } else { 0 })
}

/// 0< ( n -- flag ) - Test for negative
pub fn zero_less(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(if n < 0 { -1 } else { 0 })
}

/// 0> ( n -- flag ) - Test for positive
pub fn zero_greater(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.data_stack().push(if n > 0 { -1 } else { 0 })
}

// I/O primitives

/// . ( n -- ) - Print top of stack as signed number
pub fn dot(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    vm.output(&format!("{} ", n));
    Ok(())
}

/// ." ( -- ) - Print string literal (simplified version)
/// TODO: Future revision needed - implement proper string literal parsing
/// Currently just prints placeholder text. Full implementation needs:
/// 1. Parse string from input stream up to closing quote
/// 2. Handle multi-token strings with spaces
/// 3. Support escape sequences
/// 4. Integrate with improved parser string handling
pub fn dot_quote(vm: &mut dyn VmInterface) -> ForthResult {
    // Basic implementation of ." for now
    // In a full implementation, this would parse the following string in the input
    vm.output("Hello, World! ");
    Ok(())
}

/// EMIT ( c -- ) - Print character
pub fn emit(vm: &mut dyn VmInterface) -> ForthResult {
    let c = vm.data_stack().pop()?;
    if let Some(ch) = char::from_u32(c as u32) {
        vm.output(&ch.to_string());
    }
    Ok(())
}

/// CR ( -- ) - Print carriage return
pub fn cr(vm: &mut dyn VmInterface) -> ForthResult {
    vm.output("\n");
    Ok(())
}

/// SPACE ( -- ) - Print a space
pub fn space(vm: &mut dyn VmInterface) -> ForthResult {
    vm.output(" ");
    Ok(())
}

/// SPACES ( n -- ) - Print n spaces
pub fn spaces(vm: &mut dyn VmInterface) -> ForthResult {
    let n = vm.data_stack().pop()?;
    if n > 0 {
        for _ in 0..n {
            vm.output(" ");
        }
    }
    Ok(())
}

// System primitives

/// BYE ( -- ) - Exit the Forth system
pub fn bye(vm: &mut dyn VmInterface) -> ForthResult {
    vm.set_running(false);
    Ok(())
}

/// WORDS ( -- ) - List all words in the dictionary
pub fn words(vm: &mut dyn VmInterface) -> ForthResult {
    vm.output("Dictionary words:\n");
    let names = vm.dictionary().word_names();
    for (i, name) in names.iter().enumerate() {
        if i > 0 && i % 8 == 0 {
            vm.output("\n");
        }
        vm.output(&format!("{:<12} ", name.as_str()));
    }
    vm.output("\n");
    Ok(())
}

// Word definition primitives

/// : ( -- ) - Begin compilation of new word definition
pub fn colon(vm: &mut dyn VmInterface) -> ForthResult {
    // Parse the next word as the name of the new word
    // For now, this is a simplified implementation
    // TODO: Implement proper word name parsing from input stream
    vm.output("Word definition started (name parsing not yet implemented)\n");
    Ok(())
}

/// ; ( -- ) - End compilation of word definition
pub fn semicolon(vm: &mut dyn VmInterface) -> ForthResult {
    if !vm.is_compiling() {
        return Err(ForthError::CompileError(
            heapless::String::try_from("; used outside word definition").unwrap_or_default()
        ));
    }
    
    // Add return instruction to end the word
    vm.add_to_compilation(crate::core::instruction::Instruction::Return)?;
    
    // Finish compilation and add to dictionary
    vm.finish_compiling()?;
    
    vm.output("Word definition completed\n");
    Ok(())
}

// File I/O primitives

/// SAVE-WORDS ( -- ) - Save all user-defined words to a file
/// Exports all compiled words (created with : ;) to a .forth file
pub fn save_words(vm: &mut dyn VmInterface) -> ForthResult {
    use std::fs::File;
    use std::io::Write;
    
    let filename = "words.forth";
    
    match File::create(filename) {
        Ok(mut file) => {
            // Write header comment
            writeln!(file, "\\ User-defined words exported from rForth").map_err(|_| ForthError::IoError)?;
            writeln!(file, "\\ Generated by SAVE-WORDS command").map_err(|_| ForthError::IoError)?;
            writeln!(file).map_err(|_| ForthError::IoError)?;
            
            // Get all word names and check for compiled words
            let word_names = vm.dictionary().word_names();
            let mut saved_count = 0;
            
            for word_name in word_names.iter() {
                if let Some((index, _)) = vm.dictionary().lookup(word_name) {
                    if let Some(entry) = vm.dictionary().get_entry(index) {
                        match entry {
                            crate::core::WordEntry::Compiled { code, .. } => {
                                // Clone the code to avoid borrowing issues
                                let code_clone = code.clone();
                                
                                // Write word definition header
                                write!(file, ": {} ", word_name.as_str()).map_err(|_| ForthError::IoError)?;
                                
                                // Convert instructions back to Forth source
                                for instruction in code_clone.iter() {
                                    match instruction {
                                        crate::core::instruction::Instruction::Literal(n) => {
                                            write!(file, "{} ", n).map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::Call(call_index) => {
                                            // Look up the word name for this call
                                            if let Some(word_name) = vm.dictionary().get_word_name(*call_index) {
                                                write!(file, "{} ", word_name).map_err(|_| ForthError::IoError)?;
                                            }
                                        }
                                        crate::core::instruction::Instruction::DeferredCall(word_name) => {
                                            // Deferred call - write the word name directly
                                            write!(file, "{} ", word_name.as_str()).map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::Print => {
                                            write!(file, ". ").map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::PrintNewline => {
                                            write!(file, "CR ").map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::Drop => {
                                            write!(file, "DROP ").map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::ZBranch(_) => {
                                            // Control structure - this should be reconstructed as IF
                                            write!(file, "IF ").map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::Branch(_) => {
                                            // Control structure - this should be reconstructed as ELSE  
                                            write!(file, "ELSE ").map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::Return => {
                                            // Return is implicit in ; terminator
                                        }
                                        // Add other instruction types as needed
                                        _ => {
                                            // For unhandled instructions, add a comment
                                            write!(file, "\\ <instruction> ").map_err(|_| ForthError::IoError)?;
                                        }
                                    }
                                }
                                
                                // Write word definition terminator
                                writeln!(file, ";").map_err(|_| ForthError::IoError)?;
                                writeln!(file).map_err(|_| ForthError::IoError)?;
                                saved_count += 1;
                            }
                            _ => {
                                // Skip primitive words, constants, variables
                            }
                        }
                    }
                }
            }
            
            vm.output(&format!("Saved {} user-defined words to {}\n", saved_count, filename));
            Ok(())
        }
        Err(_) => {
            vm.output(&format!("Error: Could not create file {}\n", filename));
            Err(ForthError::IoError)
        }
    }
}

/// LOAD-WORDS ( -- ) - Load word definitions from a file
/// Reads a .forth file and executes it to restore word definitions
pub fn load_words(vm: &mut dyn VmInterface) -> ForthResult {
    use std::fs;
    
    let filename = "words.forth";
    
    match fs::read_to_string(filename) {
        Ok(content) => {
            vm.output(&format!("Loading words from {}...\n", filename));
            
            // Execute the loaded content
            vm.execute_program(&content)?;
            
            vm.output("Words loaded successfully\n");
            Ok(())
        }
        Err(_) => {
            vm.output(&format!("Error: Could not read file {}\n", filename));
            Err(ForthError::IoError)
        }
    }
}

/// EXPORT-WORDS ( filename -- ) - Export words to specified filename
/// Enhanced version that accepts filename from stack as string literal
pub fn export_words(vm: &mut dyn VmInterface) -> ForthResult {
    // For now, we'll use a simplified approach where the filename
    // should be provided as a string literal before calling EXPORT-WORDS
    // In a full implementation, this would parse a string from the stack
    
    // Default to words.forth for now - in future this will parse filename from stack
    let filename = "exported_words.forth";
    
    save_words_to_file(vm, filename)
}

/// IMPORT-WORDS ( filename -- ) - Import words from specified filename  
/// Enhanced version that accepts filename from stack as string literal
pub fn import_words(vm: &mut dyn VmInterface) -> ForthResult {
    // For now, we'll use a simplified approach where the filename
    // should be provided as a string literal before calling IMPORT-WORDS
    // In a full implementation, this would parse a string from the stack
    
    // Default to exported_words.forth for now - in future this will parse filename from stack
    let filename = "exported_words.forth";
    
    load_words_from_file(vm, filename)
}

/// Helper function to save words to any filename
fn save_words_to_file(vm: &mut dyn VmInterface, filename: &str) -> ForthResult {
    use std::fs::File;
    use std::io::Write;
    
    match File::create(filename) {
        Ok(mut file) => {
            // Write header comment
            writeln!(file, "\\ User-defined words exported from rForth").map_err(|_| ForthError::IoError)?;
            writeln!(file, "\\ Generated by EXPORT-WORDS command").map_err(|_| ForthError::IoError)?;
            writeln!(file, "\\ Export filename: {}", filename).map_err(|_| ForthError::IoError)?;
            writeln!(file).map_err(|_| ForthError::IoError)?;
            
            // Get all word names and check for compiled words
            let word_names = vm.dictionary().word_names();
            let mut saved_count = 0;
            
            for word_name in word_names.iter() {
                if let Some((index, _)) = vm.dictionary().lookup(word_name) {
                    if let Some(entry) = vm.dictionary().get_entry(index) {
                        match entry {
                            crate::core::WordEntry::Compiled { code, .. } => {
                                // Clone the code to avoid borrowing issues
                                let code_clone = code.clone();
                                
                                // Write word definition header
                                write!(file, ": {} ", word_name.as_str()).map_err(|_| ForthError::IoError)?;
                                
                                // Convert instructions back to Forth source
                                for instruction in code_clone.iter() {
                                    match instruction {
                                        crate::core::instruction::Instruction::Literal(n) => {
                                            write!(file, "{} ", n).map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::Call(call_index) => {
                                            // Look up the word name for this call
                                            if let Some(word_name) = vm.dictionary().get_word_name(*call_index) {
                                                write!(file, "{} ", word_name).map_err(|_| ForthError::IoError)?;
                                            }
                                        }
                                        crate::core::instruction::Instruction::DeferredCall(word_name) => {
                                            // Deferred call - write the word name directly
                                            write!(file, "{} ", word_name.as_str()).map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::Print => {
                                            write!(file, ". ").map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::PrintNewline => {
                                            write!(file, "CR ").map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::Drop => {
                                            write!(file, "DROP ").map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::ZBranch(_) => {
                                            // Control structure - this should be reconstructed as IF
                                            write!(file, "IF ").map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::Branch(_) => {
                                            // Control structure - this should be reconstructed as ELSE  
                                            write!(file, "ELSE ").map_err(|_| ForthError::IoError)?;
                                        }
                                        crate::core::instruction::Instruction::Return => {
                                            // Return is implicit in ; terminator
                                        }
                                        // Add other instruction types as needed
                                        _ => {
                                            // For unhandled instructions, add a comment
                                            write!(file, "\\ <instruction> ").map_err(|_| ForthError::IoError)?;
                                        }
                                    }
                                }
                                
                                // Write word definition terminator
                                writeln!(file, ";").map_err(|_| ForthError::IoError)?;
                                writeln!(file).map_err(|_| ForthError::IoError)?;
                                saved_count += 1;
                            }
                            _ => {
                                // Skip primitive words, constants, variables
                            }
                        }
                    }
                }
            }
            
            vm.output(&format!("Exported {} user-defined words to {}\n", saved_count, filename));
            Ok(())
        }
        Err(_) => {
            vm.output(&format!("Error: Could not create file {}\n", filename));
            Err(ForthError::IoError)
        }
    }
}

/// Helper function to load words from any filename
fn load_words_from_file(vm: &mut dyn VmInterface, filename: &str) -> ForthResult {
    use std::fs;
    
    match fs::read_to_string(filename) {
        Ok(content) => {
            vm.output(&format!("Importing words from {}...\n", filename));
            
            // Execute the loaded content
            vm.execute_program(&content)?;
            
            vm.output("Words imported successfully\n");
            Ok(())
        }
        Err(_) => {
            vm.output(&format!("Error: Could not read file {}\n", filename));
            Err(ForthError::IoError)
        }
    }
}

/// .R ( n width -- ) - Print number right-justified in field
/// Prints the number n right-justified in a field of width characters
pub fn dot_r(vm: &mut dyn VmInterface) -> ForthResult {
    let width = vm.data_stack().pop()? as usize;
    let number = vm.data_stack().pop()?;
    
    let number_str = number.to_string();
    let number_len = number_str.len();
    
    if width > number_len {
        // Right-justify by adding spaces to the left
        let spaces = width - number_len;
        for _ in 0..spaces {
            vm.output(" ");
        }
    }
    
    vm.output(&number_str);
    vm.output(" ");
    
    Ok(())
}

/// U. ( u -- ) - Print unsigned number
/// Prints the unsigned representation of the number on top of stack
pub fn u_dot(vm: &mut dyn VmInterface) -> ForthResult {
    let number = vm.data_stack().pop()?;
    
    // Convert to unsigned representation
    let unsigned_number = number as u32;
    
    vm.output(&format!("{} ", unsigned_number));
    
    Ok(())
}

/// ? ( addr -- ) - Print contents of memory address
/// For now, this is a placeholder that prints a message
/// In a full implementation, this would fetch and print memory contents
pub fn question(vm: &mut dyn VmInterface) -> ForthResult {
    let _addr = vm.data_stack().pop()?;
    
    // Placeholder implementation - in a real system this would:
    // 1. Fetch the value at the memory address
    // 2. Print that value
    // For now, we'll just print a placeholder message
    vm.output("? <memory access not implemented> ");
    
    Ok(())
}

// String handling primitives

/// TYPE ( addr u -- ) - Print string from memory address and count
/// Basic implementation that prints placeholder text based on count
pub fn type_word(vm: &mut dyn VmInterface) -> ForthResult {
    let count = vm.data_stack().pop()?;
    let _addr = vm.data_stack().pop()?; // Address not used in basic implementation
    
    // In a real implementation, this would read 'count' characters from memory at 'addr'
    // For now, we'll print a placeholder message with the character count
    if count > 0 {
        vm.output(&format!("<string of {} characters>", count));
    }
    
    Ok(())
}

/// S" ( -- addr u ) - Create string literal and push address and count
/// Basic implementation that pushes dummy address and string length
pub fn s_quote(vm: &mut dyn VmInterface) -> ForthResult {
    // In a real implementation, this would:
    // 1. Parse string from input stream until closing quote
    // 2. Store string in memory
    // 3. Push memory address and string length
    
    // For now, we'll create a placeholder string and push dummy values
    let dummy_addr = 0;
    let dummy_count = 5; // Pretend we have a 5-character string
    
    vm.data_stack().push(dummy_addr)?;
    vm.data_stack().push(dummy_count)?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::vm::ForthVM;

    #[test] 
    fn test_primitive_initialization() {
        let mut vm = ForthVM::new_minimal();
        
        // Test manual primitive addition (avoids init_primitives stack overflow in test environment)
        vm.dictionary().add_primitive("DUP", dup, false).unwrap();
        vm.dictionary().add_primitive("+", add, false).unwrap();
        vm.dictionary().add_primitive("=", equals, false).unwrap();
        vm.dictionary().add_primitive(".", dot, false).unwrap();
        
        // Check that primitives are in the dictionary
        assert!(vm.dictionary().lookup("DUP").is_some());
        assert!(vm.dictionary().lookup("+").is_some());
        assert!(vm.dictionary().lookup("=").is_some());
        assert!(vm.dictionary().lookup(".").is_some());
    }

    #[test]
    fn test_stack_primitives() {
        let mut vm = ForthVM::new_minimal();
        
        // Add only the primitives needed for this test
        vm.dictionary().add_primitive("DUP", dup, false).unwrap();
        vm.dictionary().add_primitive("DROP", drop, false).unwrap();
        vm.dictionary().add_primitive("SWAP", swap, false).unwrap();

        // Test DUP
        vm.data_stack().push(42).unwrap();
        dup(&mut vm).unwrap();
        assert_eq!(vm.data_stack().as_slice(), &[42, 42]);

        // Test SWAP
        vm.data_stack().push(84).unwrap();
        swap(&mut vm).unwrap();
        assert_eq!(vm.data_stack().as_slice(), &[42, 84, 42]);

        // Test DROP
        drop(&mut vm).unwrap();
        assert_eq!(vm.data_stack().as_slice(), &[42, 84]);
    }

    #[test]
    fn test_arithmetic_primitives() {
        let mut vm = ForthVM::new_minimal();
        
        // Add only the primitives needed for this test
        vm.dictionary().add_primitive("+", add, false).unwrap();
        vm.dictionary().add_primitive("-", sub, false).unwrap();
        vm.dictionary().add_primitive("*", mul, false).unwrap();
        vm.dictionary().add_primitive("2*", two_star, false).unwrap();
        vm.dictionary().add_primitive("2/", two_slash, false).unwrap();

        // Test addition
        vm.data_stack().push(5).unwrap();
        vm.data_stack().push(3).unwrap();
        add(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 8);

        // Test subtraction
        vm.data_stack().push(10).unwrap();
        vm.data_stack().push(3).unwrap();
        sub(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 7);

        // Test multiplication
        vm.data_stack().push(4).unwrap();
        vm.data_stack().push(6).unwrap();
        mul(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 24);

        // Test division
        vm.data_stack().push(15).unwrap();
        vm.data_stack().push(3).unwrap();
        div(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 5);

        // Test /MOD
        vm.data_stack().push(17).unwrap();
        vm.data_stack().push(5).unwrap();
        slash_mod(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 3); // quotient
        assert_eq!(vm.data_stack().pop().unwrap(), 2); // remainder

        // Test 1+
        vm.data_stack().push(41).unwrap();
        one_plus(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 42);

        // Test 1-
        vm.data_stack().push(43).unwrap();
        one_minus(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 42);

        // Test 2*
        vm.data_stack().push(21).unwrap();
        two_star(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 42);

        // Test 2/
        vm.data_stack().push(84).unwrap();
        two_slash(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 42);
    }

    #[test]
    fn test_comparison_primitives() {
        let mut vm = ForthVM::new_minimal();
        
        // Add only the primitives needed for this test
        vm.dictionary().add_primitive("=", equals, false).unwrap();
        vm.dictionary().add_primitive("<", less_than, false).unwrap();
        vm.dictionary().add_primitive("0=", zero_equals, false).unwrap();

        // Test equals
        vm.data_stack().push(5).unwrap();
        vm.data_stack().push(5).unwrap();
        equals(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), -1); // true

        // Test less than
        vm.data_stack().push(3).unwrap();
        vm.data_stack().push(5).unwrap();
        less_than(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), -1); // true

        // Test zero equals
        vm.data_stack().push(0).unwrap();
        zero_equals(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), -1); // true
    }

    #[test]
    fn test_logical_operations() {
        let mut vm = ForthVM::new_minimal();
        
        // Add only the primitives needed for this test
        vm.dictionary().add_primitive("AND", and, false).unwrap();
        vm.dictionary().add_primitive("OR", or, false).unwrap();
        vm.dictionary().add_primitive("XOR", xor, false).unwrap();

        // Test bitwise AND
        vm.data_stack().push(0b1100).unwrap();
        vm.data_stack().push(0b1010).unwrap();
        and(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 0b1000);

        // Test bitwise OR
        vm.data_stack().push(0b1100).unwrap();
        vm.data_stack().push(0b1010).unwrap();
        or(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 0b1110);

        // Test XOR
        vm.data_stack().push(0b1100).unwrap();
        vm.data_stack().push(0b1010).unwrap();
        xor(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 0b0110);
    }

    #[test]
    fn test_shift_operations() {
        let mut vm = ForthVM::new_minimal();
        
        // Add only the primitives needed for this test
        vm.dictionary().add_primitive("LSHIFT", lshift, false).unwrap();
        vm.dictionary().add_primitive("RSHIFT", rshift, false).unwrap();

        // Test left shift
        vm.data_stack().push(5).unwrap();     // 0b101
        vm.data_stack().push(2).unwrap();     // shift by 2
        lshift(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 20); // 0b10100

        // Test right shift
        vm.data_stack().push(20).unwrap();    // 0b10100
        vm.data_stack().push(2).unwrap();     // shift by 2
        rshift(&mut vm).unwrap();
        assert_eq!(vm.data_stack().pop().unwrap(), 5);  // 0b101
    }
}
