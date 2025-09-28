//! Very basic test to check VM initialization

use rforth::core::vm::ForthVM;

fn main() {
    println!("Creating VM...");
    
    // Try to create a VM without executing anything
    let _vm = ForthVM::new_minimal();
    
    println!("VM created successfully.");
}
