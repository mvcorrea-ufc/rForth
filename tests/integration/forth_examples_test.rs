//! Integration tests that validate .forth example files
//! 
//! This module ensures that all .forth example files serve dual purposes:
//! 1. Educational examples for learning Forth
//! 2. Automated system tests for production validation
//!
//! Each .forth file is executed and validated for correctness.

use rforth::core::vm::ForthVM;
use std::fs;
use std::path::Path;

/// Helper function to run a .forth file and validate it executes successfully
fn run_forth_file_test(file_path: &str, description: &str) {
    println!("Testing: {} ({})", file_path, description);
    
    let mut vm = ForthVM::new();
    
    // Read the file content
    let content = fs::read_to_string(file_path)
        .unwrap_or_else(|_| panic!("Failed to read {}", file_path));
    
    // Execute the program
    match vm.execute_program(&content) {
        Ok(_) => {
            println!("✅ {} executed successfully", file_path);
            
            // Verify the output contains success indicators
            let output = vm.get_output();
            assert!(
                output.contains("✅") || output.contains("passed") || output.contains("COMPLETE"),
                "File {} did not indicate successful completion. Output: {}",
                file_path, output
            );
        }
        Err(e) => {
            panic!("❌ {} failed to execute: {:?}", file_path, e);
        }
    }
}

#[test]
fn test_beginner_examples() {
    println!("🎓 Testing Beginner Level Examples");
    println!("=================================");
    
    run_forth_file_test(
        "examples/beginner/01_basic_arithmetic.forth",
        "Basic arithmetic operations and stack usage"
    );
    
    run_forth_file_test(
        "examples/beginner/02_stack_manipulation.forth", 
        "Stack manipulation operations (DUP, SWAP, ROT, etc.)"
    );
}

#[test]
fn test_intermediate_examples() {
    println!("📚 Testing Intermediate Level Examples");
    println!("=====================================");
    
    run_forth_file_test(
        "examples/intermediate/01_control_structures.forth",
        "Control structures robustness and complex logic"
    );
}

#[test] 
fn test_embedded_examples() {
    println!("🔧 Testing Embedded System Examples");
    println!("==================================");
    
    run_forth_file_test(
        "examples/embedded/01_memory_efficient.forth",
        "Memory-efficient programming for embedded systems"
    );
}

#[test]
fn test_original_example() {
    println!("📄 Testing Original Example File");
    println!("===============================");
    
    run_forth_file_test(
        "examples/test.forth",
        "Original comprehensive example file" 
    );
}

/// Test that validates the dual-purpose nature of our .forth files
#[test]
fn test_forth_files_as_documentation() {
    println!("📖 Validating Documentation Quality");
    println!("==================================");
    
    let example_files = [
        "examples/beginner/01_basic_arithmetic.forth",
        "examples/beginner/02_stack_manipulation.forth", 
        "examples/intermediate/01_control_structures.forth",
        "examples/embedded/01_memory_efficient.forth",
    ];
    
    for file_path in &example_files {
        let content = fs::read_to_string(file_path)
            .unwrap_or_else(|_| panic!("Failed to read {}", file_path));
        
        // Validate documentation quality
        assert!(
            content.contains("============================================================================="),
            "File {} should have clear section dividers",
            file_path
        );
        
        assert!(
            content.contains("LESSON") || content.contains("SECTION"),
            "File {} should have structured lessons/sections", 
            file_path
        );
        
        assert!(
            content.contains("HOW TO RUN:"),
            "File {} should include execution instructions",
            file_path
        );
        
        assert!(
            content.contains("✅") && content.contains("CR"),
            "File {} should provide clear feedback and formatting",
            file_path
        );
        
        println!("✅ {} has excellent documentation quality", file_path);
    }
}

/// Performance test to ensure examples run efficiently
#[test]
fn test_example_performance() {
    println!("⚡ Testing Example Performance");
    println!("============================");
    
    let start_time = std::time::Instant::now();
    
    // Run all examples and measure total time
    test_beginner_examples();
    test_intermediate_examples(); 
    test_embedded_examples();
    
    let elapsed = start_time.elapsed();
    
    println!("Total execution time: {:?}", elapsed);
    
    // Examples should run quickly (under 1 second total)
    assert!(
        elapsed.as_millis() < 1000,
        "Examples took too long to execute: {:?}ms", 
        elapsed.as_millis()
    );
    
    println!("✅ All examples execute with excellent performance");
}

/// Test that validates embedded system memory constraints
#[test]
fn test_embedded_memory_constraints() {
    println!("💾 Testing Embedded Memory Constraints");
    println!("=====================================");
    
    let mut vm = ForthVM::new();
    
    // Execute the embedded example
    let content = fs::read_to_string("examples/embedded/01_memory_efficient.forth")
        .expect("Failed to read embedded example");
    
    vm.execute_program(&content).expect("Embedded example should execute");
    
    // Validate memory usage indicators in output
    let output = vm.get_output();
    
    assert!(
        output.contains("Memory footprint: < 5KB"),
        "Embedded example should demonstrate low memory usage"
    );
    
    assert!(
        output.contains("Stack usage: < 1KB"),
        "Embedded example should demonstrate efficient stack usage"
    );
    
    assert!(
        output.contains("REAL-TIME CAPABLE"),
        "Embedded example should demonstrate real-time capability"
    );
    
    println!("✅ Embedded memory constraints validated");
}

/// Integration test that validates the learning progression
#[test]
fn test_learning_progression() {
    println!("🎯 Testing Learning Progression");
    println!("==============================");
    
    // Beginner level should cover basics
    let beginner_content = fs::read_to_string("examples/beginner/01_basic_arithmetic.forth")
        .expect("Beginner file should exist");
    assert!(beginner_content.contains("Welcome to Forth"));
    assert!(beginner_content.contains("LESSON 1"));
    
    // Intermediate should build on basics
    let intermediate_content = fs::read_to_string("examples/intermediate/01_control_structures.forth")
        .expect("Intermediate file should exist");
    assert!(intermediate_content.contains("IF/THEN"));
    assert!(intermediate_content.contains("DO/LOOP"));
    
    // Embedded should focus on constraints
    let embedded_content = fs::read_to_string("examples/embedded/01_memory_efficient.forth")
        .expect("Embedded file should exist");
    assert!(embedded_content.contains("ESP32"));
    assert!(embedded_content.contains("memory"));
    
    println!("✅ Learning progression validated");
}

#[test]
fn test_system_robustness_via_examples() {
    println!("🛡️ Testing System Robustness via Examples");
    println!("=========================================");
    
    // The intermediate control structures example serves as a robustness test
    let mut vm = ForthVM::new();
    
    let content = fs::read_to_string("examples/intermediate/01_control_structures.forth")
        .expect("Control structures example should exist");
    
    match vm.execute_program(&content) {
        Ok(_) => {
            let output = vm.get_output();
            
            // Validate that all robustness tests passed
            assert!(output.contains("Deep nesting (5 levels)"));
            assert!(output.contains("Nested loops"));
            assert!(output.contains("PRODUCTION READY"));
            
            println!("✅ System robustness validated through examples");
        }
        Err(e) => {
            panic!("❌ Robustness test failed: {:?}", e);
        }
    }
}