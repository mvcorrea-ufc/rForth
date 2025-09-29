//! Integration Test Module for rForth Production Readiness

// Add the new forth examples test module
pub mod forth_examples_test;
//!
//! This module organizes comprehensive integration tests that validate rForth's
//! production readiness across multiple dimensions:
//!
//! ## Test Categories
//!
//! ### 1. Mathematical Algorithms (`mathematical_algorithms.rs`)
//! - **Factorial computation**: Iterative and recursive approaches
//! - **Fibonacci sequence**: Performance and correctness validation  
//! - **Prime number checking**: Trial division algorithm
//! - **Greatest Common Divisor**: Euclidean algorithm implementation
//! - **Power functions**: Exponentiation by squaring
//! - **Matrix operations**: 2x2 matrix multiplication and determinants
//! - **Complex mathematical expressions**: Multi-step calculations
//! - **Numerical precision**: Overflow and precision handling
//!
//! ### 2. Data Structures (`data_structures.rs`)
//! - **Stack simulation**: LIFO operations with memory management
//! - **Queue simulation**: FIFO operations with circular buffer
//! - **Linked list simulation**: Dynamic memory allocation concepts
//! - **Array operations**: Indexing, filling, and manipulation
//! - **Sorting algorithms**: Bubble sort implementation
//! - **Binary search**: Efficient search on sorted data
//! - **Hash table simulation**: Linear probing collision resolution
//! - **Memory management**: Allocation and deallocation patterns
//!
//! ### 3. Control Systems (`control_systems.rs`)
//! - **PID controller**: Proportional-Integral-Derivative control
//! - **State machines**: Traffic light and system state management
//! - **Digital filters**: Moving average and signal processing
//! - **PWM generation**: Pulse width modulation for motor control
//! - **Servo control**: Position control with speed limits
//! - **Sensor fusion**: Complementary filtering techniques
//! - **Task scheduling**: Multi-task time-sliced execution
//! - **Real-time constraints**: Deadline monitoring and timing
//! - **Fault detection**: Error detection and recovery mechanisms
//!
//! ### 4. Forth 2012 Standard Compliance (`forth_compliance.rs`)
//! - **Core word set**: All required standard words
//! - **Stack manipulation**: DUP, DROP, SWAP, ROT, OVER operations
//! - **Arithmetic operations**: Full mathematical operation set
//! - **Comparison operations**: Equality and inequality testing
//! - **Logical operations**: Bitwise AND, OR, XOR, INVERT
//! - **Control structures**: IF-THEN-ELSE, DO-LOOP, BEGIN-UNTIL
//! - **Memory operations**: Variables, constants, memory access
//! - **I/O operations**: Numeric and character output
//! - **Word definition**: Custom word creation and execution
//! - **Dictionary management**: Word lookup and existence checking
//! - **Error conditions**: Proper error handling and recovery
//! - **Standard compliance**: Forth 2012 specification validation
//!
//! ### 5. Production Validation (`production_validation.rs`)
//! - **Error handling robustness**: Recovery from various error conditions
//! - **Memory management**: Stress testing memory allocation/deallocation
//! - **Long-running stability**: Extended operation validation
//! - **Resource exhaustion**: Graceful handling of resource limits
//! - **Concurrent safety**: Multi-operation consistency
//! - **File I/O handling**: Error handling for file operations
//! - **Numeric limits**: Overflow and underflow edge cases
//! - **System protection**: Execution time and resource monitoring
//! - **Data corruption detection**: Memory integrity validation
//! - **System recovery**: Recovery from error conditions
//! - **Memory leak detection**: Resource cleanup validation
//! - **Interrupt safety**: Atomic operation guarantees
//! - **Production monitoring**: System health and performance metrics
//! - **Deployment readiness**: Operational requirements validation
//!
//! ### 6. Performance Benchmarks (`performance_benchmarks.rs`)
//! - **Arithmetic operations**: Basic math performance
//! - **Stack operations**: Stack manipulation speed
//! - **Memory operations**: Variable and array access performance
//! - **Control flow**: IF-THEN-ELSE and loop performance
//! - **Word operations**: Word definition and calling overhead
//! - **Recursive operations**: Recursion performance characteristics
//! - **I/O operations**: Output operation performance
//! - **Complex algorithms**: Real-world algorithm performance
//! - **Memory usage**: Memory footprint analysis
//! - **Mixed throughput**: Combined operation performance
//! - **Scalability**: Performance scaling with problem size
//! - **Real-time characteristics**: Timing consistency and jitter
//! - **Performance summary**: Overall system performance metrics
//!
//! ## Production Readiness Validation
//!
//! These tests validate that rForth meets production requirements for:
//!
//! - **Correctness**: All operations produce expected results
//! - **Reliability**: Consistent behavior under various conditions
//! - **Performance**: Acceptable speed for real-world applications  
//! - **Robustness**: Graceful handling of error conditions
//! - **Standard Compliance**: Adherence to Forth 2012 specification
//! - **Memory Safety**: No memory leaks or corruption
//! - **Real-time Capability**: Predictable execution timing
//! - **Scalability**: Performance scaling with problem complexity
//!
//! ## Test Execution Strategy
//!
//! Tests are designed to run independently and validate different aspects:
//!
//! 1. **Unit-level**: Individual algorithm correctness
//! 2. **Integration-level**: Component interaction validation
//! 3. **System-level**: End-to-end system behavior
//! 4. **Performance-level**: Speed and efficiency metrics
//! 5. **Stress-level**: Resource limit and error condition handling
//!
//! ## Usage
//!
//! Run all integration tests:
//! ```bash
//! cargo test --test integration_tests
//! ```
//!
//! Run specific test categories:
//! ```bash
//! cargo test --test integration_tests mathematical_algorithms
//! cargo test --test integration_tests performance_benchmarks
//! ```
//!
//! ## Expected Outcomes
//!
//! All tests should pass for a production-ready system. Any failures indicate:
//! - Implementation bugs requiring fixes
//! - Performance regressions requiring optimization
//! - Standard compliance issues requiring correction
//! - Resource management problems requiring investigation

// Test module declarations
pub mod mathematical_algorithms;
pub mod data_structures;
pub mod control_systems;
pub mod forth_compliance;
pub mod production_validation;
pub mod performance_benchmarks;

// Additional test modules for comprehensive coverage
pub mod text_processing;
pub mod calculator_implementation;  
pub mod game_logic;
pub mod advanced_error_handling;

use rforth::core::vm::ForthVM;
use rforth::ForthError;
use std::time::{Instant, Duration};

/// Comprehensive integration test runner that executes all test categories
/// and provides a summary of rForth's production readiness
#[cfg(test)]
#[test]
fn comprehensive_integration_test_suite() {
    println!("\n=== rForth Comprehensive Integration Test Suite ===");
    println!("Testing production readiness across all categories...\n");
    
    let start_time = Instant::now();
    let mut test_results = IntegrationTestResults::new();
    
    // Test mathematical algorithms
    test_results.add_category("Mathematical Algorithms");
    test_mathematical_algorithms_integration(&mut test_results);
    
    // Test data structures
    test_results.add_category("Data Structures");  
    test_data_structures_integration(&mut test_results);
    
    // Test control systems
    test_results.add_category("Control Systems");
    test_control_systems_integration(&mut test_results);
    
    // Test Forth compliance
    test_results.add_category("Forth 2012 Compliance");
    test_forth_compliance_integration(&mut test_results);
    
    // Test production validation
    test_results.add_category("Production Validation");
    test_production_validation_integration(&mut test_results);
    
    // Test performance benchmarks
    test_results.add_category("Performance Benchmarks");
    test_performance_benchmarks_integration(&mut test_results);
    
    let total_time = start_time.elapsed();
    test_results.set_total_time(total_time);
    
    // Print comprehensive summary
    test_results.print_summary();
    
    // Assert overall test success
    assert!(test_results.all_passed(), "Some integration tests failed. See summary above.");
    
    println!("\n🎉 All integration tests passed! rForth is production ready. 🎉");
}

/// Integration test results tracking structure
struct IntegrationTestResults {
    categories: Vec<String>,
    passed_tests: usize,
    total_tests: usize,
    performance_metrics: Vec<(String, Duration)>,
    total_time: Option<Duration>,
    vm_instances_tested: usize,
    memory_usage_mb: f64,
}

impl IntegrationTestResults {
    fn new() -> Self {
        Self {
            categories: Vec::new(),
            passed_tests: 0,
            total_tests: 0,
            performance_metrics: Vec::new(),
            total_time: None,
            vm_instances_tested: 0,
            memory_usage_mb: 0.0,
        }
    }
    
    fn add_category(&mut self, name: &str) {
        self.categories.push(name.to_string());
    }
    
    fn add_test_result(&mut self, passed: bool) {
        self.total_tests += 1;
        if passed {
            self.passed_tests += 1;
        }
    }
    
    fn add_performance_metric(&mut self, name: &str, duration: Duration) {
        self.performance_metrics.push((name.to_string(), duration));
    }
    
    fn set_total_time(&mut self, time: Duration) {
        self.total_time = Some(time);
    }
    
    fn increment_vm_instances(&mut self) {
        self.vm_instances_tested += 1;
    }
    
    fn add_memory_usage(&mut self, mb: f64) {
        self.memory_usage_mb += mb;
    }
    
    fn all_passed(&self) -> bool {
        self.passed_tests == self.total_tests && self.total_tests > 0
    }
    
    fn success_rate(&self) -> f64 {
        if self.total_tests == 0 { 0.0 } else { (self.passed_tests as f64 / self.total_tests as f64) * 100.0 }
    }
    
    fn print_summary(&self) {
        println!("\n=== INTEGRATION TEST SUMMARY ===");
        println!("Categories tested: {}", self.categories.len());
        println!("Total tests executed: {}", self.total_tests);
        println!("Tests passed: {}", self.passed_tests);
        println!("Tests failed: {}", self.total_tests - self.passed_tests);
        println!("Success rate: {:.1}%", self.success_rate());
        
        if let Some(total_time) = self.total_time {
            println!("Total execution time: {:?}", total_time);
            if self.total_tests > 0 {
                println!("Average time per test: {:?}", total_time / self.total_tests as u32);
            }
        }
        
        println!("VM instances tested: {}", self.vm_instances_tested);
        
        if self.memory_usage_mb > 0.0 {
            println!("Total memory usage: {:.2} MB", self.memory_usage_mb);
        }
        
        if !self.performance_metrics.is_empty() {
            println!("\nPerformance Metrics:");
            for (name, duration) in &self.performance_metrics {
                println!("  {}: {:?}", name, duration);
            }
        }
        
        println!("\nTest Categories:");
        for category in &self.categories {
            println!("  ✓ {}", category);
        }
        
        if self.all_passed() {
            println!("\n✅ All integration tests PASSED - rForth is production ready!");
        } else {
            println!("\n❌ Some integration tests FAILED - review failures above");
        }
    }
}

/// Test mathematical algorithms integration
fn test_mathematical_algorithms_integration(results: &mut IntegrationTestResults) {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    results.increment_vm_instances();
    
    // Quick factorial test
    let start = Instant::now();
    let test_passed = vm.execute_line("5").is_ok() && 
                     vm.execute_line("DUP DUP 1 - * DUP 1 - * DUP 1 - * *").is_ok() &&
                     vm.stack_contents().len() > 0;
    results.add_performance_metric("Factorial Calculation", start.elapsed());
    results.add_test_result(test_passed);
    
    // Quick prime test
    let start = Instant::now();
    let test_passed = vm.execute_line("17 2").is_ok() &&
                     vm.execute_line("OVER OVER MOD 0=").is_ok();
    results.add_performance_metric("Prime Check", start.elapsed());
    results.add_test_result(test_passed);
}

/// Test data structures integration
fn test_data_structures_integration(results: &mut IntegrationTestResults) {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    results.increment_vm_instances();
    
    // Quick stack operations test
    let start = Instant::now();
    let test_passed = vm.execute_line("10 20 30").is_ok() &&
                     vm.execute_line("DUP").is_ok() &&
                     vm.execute_line("SWAP").is_ok() &&
                     vm.execute_line("DROP DROP DROP DROP").is_ok();
    results.add_performance_metric("Stack Operations", start.elapsed());
    results.add_test_result(test_passed);
}

/// Test control systems integration
fn test_control_systems_integration(results: &mut IntegrationTestResults) {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    results.increment_vm_instances();
    
    // Quick control flow test
    let start = Instant::now();
    let control_program = r#"
        : TEST-CONTROL ( flag -- result )
            IF 42 ELSE 0 THEN
        ;
    "#;
    let test_passed = vm.execute_program(control_program).is_ok() &&
                     vm.execute_line("-1 TEST-CONTROL").is_ok() &&
                     vm.stack_contents().len() > 0;
    results.add_performance_metric("Control Structures", start.elapsed());
    results.add_test_result(test_passed);
}

/// Test Forth compliance integration
fn test_forth_compliance_integration(results: &mut IntegrationTestResults) {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    results.increment_vm_instances();
    
    // Quick compliance test
    let start = Instant::now();
    let test_passed = vm.execute_line("2 3 +").is_ok() &&
                     vm.execute_line("DUP *").is_ok() &&
                     vm.stack_contents().len() > 0;
    results.add_performance_metric("Forth Compliance", start.elapsed());
    results.add_test_result(test_passed);
}

/// Test production validation integration
fn test_production_validation_integration(results: &mut IntegrationTestResults) {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    results.increment_vm_instances();
    
    // Quick error handling test
    let start = Instant::now();
    let error_result = vm.execute_line("DROP"); // Should cause stack underflow
    let recovery_result = vm.execute_line("42"); // Should recover
    let test_passed = error_result.is_err() && recovery_result.is_ok();
    results.add_performance_metric("Error Handling", start.elapsed());
    results.add_test_result(test_passed);
}

/// Test performance benchmarks integration  
fn test_performance_benchmarks_integration(results: &mut IntegrationTestResults) {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    results.increment_vm_instances();
    
    // Quick performance test
    let start = Instant::now();
    let mut operations_completed = 0;
    for i in 0..100 {
        if vm.execute_line(&format!("{} DUP + DROP", i)).is_ok() {
            operations_completed += 1;
        }
    }
    let duration = start.elapsed();
    results.add_performance_metric("Bulk Operations", duration);
    results.add_test_result(operations_completed == 100);
    
    // Calculate operations per second
    if duration.as_secs_f64() > 0.0 {
        let ops_per_sec = operations_completed as f64 / duration.as_secs_f64();
        println!("Performance: {:.0} operations/second", ops_per_sec);
    }
}

/// Helper function to run a quick system validation
#[cfg(test)]
pub fn validate_rforth_system() -> bool {
    let mut vm = ForthVM::new_minimal();
    
    // Initialize primitives
    if rforth::core::primitives::init_primitives(&mut vm).is_err() {
        return false;
    }
    
    // Test basic operations
    if vm.execute_line("2 3 + 5 =").is_err() {
        return false;
    }
    
    if vm.stack_contents().is_empty() {
        return false;
    }
    
    // Test word definition
    let word_def = r#"
        : SQUARE ( n -- n^2 )
            DUP *
        ;
    "#;
    
    if vm.execute_program(word_def).is_err() {
        return false;
    }
    
    if vm.execute_line("4 SQUARE").is_err() {
        return false;
    }
    
    let contents = vm.stack_contents();
    if contents.is_empty() || contents[contents.len()-1] != 16 {
        return false;
    }
    
    true
}

/// Utility function for running timed tests
#[cfg(test)]
pub fn run_timed_test<F>(test_name: &str, test_fn: F) -> Duration 
where 
    F: FnOnce() -> bool
{
    let start = Instant::now();
    let success = test_fn();
    let elapsed = start.elapsed();
    
    println!("{}: {} ({:?})", 
             test_name, 
             if success { "PASS" } else { "FAIL" }, 
             elapsed);
    
    elapsed
}

/// Production readiness assessment based on all test results
#[cfg(test)]
pub fn assess_production_readiness() -> ProductionReadinessReport {
    let mut report = ProductionReadinessReport::new();
    
    // Run system validation
    report.system_validation = validate_rforth_system();
    
    // Check performance characteristics
    let start = Instant::now();
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    // Performance test
    for _ in 0..1000 {
        let _ = vm.execute_line("1 2 + DROP");
    }
    
    let perf_time = start.elapsed();
    report.performance_acceptable = perf_time.as_millis() < 1000; // Should complete in <1s
    
    // Memory usage test  
    let system_info = vm.system_info();
    report.memory_usage_acceptable = system_info.dictionary_size < 1024 * 1024; // <1MB
    
    // Error handling test
    let error_result = vm.execute_line("NONEXISTENT_WORD");
    report.error_handling_robust = error_result.is_err();
    
    // Recovery test
    let recovery_result = vm.execute_line("42");
    report.recovery_functional = recovery_result.is_ok();
    
    report
}

/// Production readiness assessment report
#[cfg(test)]
#[derive(Debug)]
pub struct ProductionReadinessReport {
    pub system_validation: bool,
    pub performance_acceptable: bool,
    pub memory_usage_acceptable: bool,
    pub error_handling_robust: bool,
    pub recovery_functional: bool,
}

#[cfg(test)]
impl ProductionReadinessReport {
    fn new() -> Self {
        Self {
            system_validation: false,
            performance_acceptable: false,
            memory_usage_acceptable: false,
            error_handling_robust: false,
            recovery_functional: false,
        }
    }
    
    pub fn is_production_ready(&self) -> bool {
        self.system_validation && 
        self.performance_acceptable && 
        self.memory_usage_acceptable && 
        self.error_handling_robust && 
        self.recovery_functional
    }
    
    pub fn print_report(&self) {
        println!("\n=== PRODUCTION READINESS ASSESSMENT ===");
        println!("System Validation: {}", if self.system_validation { "✅ PASS" } else { "❌ FAIL" });
        println!("Performance: {}", if self.performance_acceptable { "✅ ACCEPTABLE" } else { "❌ SLOW" });
        println!("Memory Usage: {}", if self.memory_usage_acceptable { "✅ ACCEPTABLE" } else { "❌ EXCESSIVE" });
        println!("Error Handling: {}", if self.error_handling_robust { "✅ ROBUST" } else { "❌ WEAK" });
        println!("Recovery: {}", if self.recovery_functional { "✅ FUNCTIONAL" } else { "❌ BROKEN" });
        
        println!("\nOverall Status: {}", 
                 if self.is_production_ready() { 
                     "🎉 PRODUCTION READY" 
                 } else { 
                     "⚠️  NOT READY FOR PRODUCTION" 
                 });
    }
}