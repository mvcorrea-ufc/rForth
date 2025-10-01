//! Demonstration of rForth protection mechanisms
//!
//! # HOW TO RUN THIS EXAMPLE:
//! ```bash
//! # From the project root directory:
//! cargo run --example protection_demo
//!
//! # Or compile and run separately:
//! cargo build --example protection_demo
//! ./target/debug/examples/protection_demo
//!
//! # Run with tests:
//! cargo test --example protection_demo
//! ```
//!
//! # WHAT THIS EXAMPLE DEMONSTRATES:
//! - Different protection configuration presets (development, production, embedded)
//! - Stack overflow protection and monitoring
//! - Instruction count limits and timeouts
//! - Runtime protection statistics
//! - Dynamic protection configuration changes
//!
//! # LEARNING OBJECTIVES:
//! - Understand production safety requirements
//! - Learn to configure protection for different environments
//! - See how to monitor system resource usage
//! - Practice safe Forth programming patterns
//!
//! # PRODUCTION USE CASES:
//! - Embedded systems with strict memory constraints
//! - Web services requiring DoS protection
//! - Industrial control systems needing reliability
//! - Multi-tenant systems requiring isolation
//!
//! This example shows how to use the comprehensive protection system
//! to make rForth safe for production deployment.

use rforth::core::{
    vm::ForthVM,
    protection::ProtectionConfig,
};

fn main() {
    println!("rForth Protection System Demonstration");
    println!("=====================================\n");

    // 1. Different protection configurations
    demonstrate_protection_configs();
    
    // 2. Basic protection features
    demonstrate_basic_protection();
    
    // 3. Stack monitoring
    demonstrate_stack_monitoring();
    
    // 4. Configuration management
    demonstrate_configuration();
}

fn demonstrate_protection_configs() {
    println!("1. Protection Configuration Presets");
    println!("-----------------------------------");
    
    let dev_vm = ForthVM::new_with_protection(ProtectionConfig::development());
    let prod_vm = ForthVM::new_production();
    let embedded_vm = ForthVM::new_embedded();
    let unprotected_vm = ForthVM::new_unprotected();
    
    println!("Development config - max data stack: {}", 
             dev_vm.protection_config().stack_protection.max_data_stack_depth);
    println!("Production config - max data stack: {}", 
             prod_vm.protection_config().stack_protection.max_data_stack_depth);
    println!("Embedded config - max data stack: {}", 
             embedded_vm.protection_config().stack_protection.max_data_stack_depth);
    println!("Unprotected config - protection enabled: {}", 
             unprotected_vm.protection_config().enabled);
    println!();
}

fn demonstrate_basic_protection() {
    println!("2. Basic Protection Features");
    println!("----------------------------");
    
    let mut vm = ForthVM::new_production();
    
    // Execute a simple program safely
    match vm.execute_line("1 2 + 3 *") {
        Ok(_) => {
            let stats = vm.protection_stats();
            println!("✓ Simple arithmetic executed successfully");
            println!("  Instructions executed: {}", stats.instruction_count);
            println!("  Max data stack depth: {}", stats.max_depths.data_stack);
        }
        Err(e) => {
            println!("✗ Execution failed: {:?}", e);
        }
    }
    println!();
}

fn demonstrate_stack_monitoring() {
    println!("3. Stack Monitoring");
    println!("------------------");
    
    let mut vm = ForthVM::new_with_protection(ProtectionConfig::embedded());
    
    // Test stack operations within limits
    match vm.execute_program("1 2 3 4 5 DUP SWAP ROT") {
        Ok(_) => {
            let stats = vm.protection_stats();
            println!("✓ Stack operations completed successfully");
            println!("  Max data stack usage: {}/{}", 
                     stats.max_depths.data_stack,
                     vm.protection_config().stack_protection.max_data_stack_depth);
        }
        Err(e) => {
            println!("✗ Stack operations failed: {:?}", e);
        }
    }
    println!();
}

fn demonstrate_configuration() {
    println!("4. Dynamic Configuration");
    println!("------------------------");
    
    let mut vm = ForthVM::new_production();
    
    println!("Initial protection enabled: {}", vm.protection_config().enabled);
    
    // Disable protection
    vm.set_protection_enabled(false);
    println!("After disabling: {}", vm.protection_config().enabled);
    
    // Re-enable protection
    vm.set_protection_enabled(true);
    println!("After re-enabling: {}", vm.protection_config().enabled);
    
    // Change configuration
    vm.set_protection_config(ProtectionConfig::embedded());
    println!("Changed to embedded config - max stack depth: {}", 
             vm.protection_config().stack_protection.max_data_stack_depth);
    
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rforth::ForthError;

    #[test]
    fn test_protection_demo_basic() {
        // Just test that we can create and configure VMs
        let _vm1 = ForthVM::new_production();
        let _vm2 = ForthVM::new_embedded();
        let _vm3 = ForthVM::new_unprotected();
        
        // Test basic configuration
        let mut vm = ForthVM::new_production();
        assert!(vm.protection_config().enabled);
        
        vm.set_protection_enabled(false);
        assert!(!vm.protection_config().enabled);
    }
    
    #[test]
    fn test_protection_configs_hierarchy() {
        let dev = ProtectionConfig::development();
        let prod = ProtectionConfig::production();
        let embedded = ProtectionConfig::embedded();
        
        // Development should have the most generous limits
        assert!(dev.stack_protection.max_data_stack_depth >= prod.stack_protection.max_data_stack_depth);
        assert!(prod.stack_protection.max_data_stack_depth >= embedded.stack_protection.max_data_stack_depth);
        
        // All should have reasonable instruction limits
        assert!(dev.execution_timeout.max_instructions > 1000);
        assert!(prod.execution_timeout.max_instructions > 100);
        assert!(embedded.execution_timeout.max_instructions > 10);
    }
    
    #[test]
    fn test_simple_execution_works() {
        let mut vm = ForthVM::new_embedded();
        
        // Simple operations should work
        assert!(vm.execute_line("1").is_ok());
        assert!(vm.execute_line("2").is_ok());
        assert!(vm.execute_line("+").is_ok());
        
        let stats = vm.protection_stats();
        assert!(stats.instruction_count > 0);
    }
}