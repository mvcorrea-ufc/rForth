#[cfg(test)]
mod tests {
    use std::path::Path;
    
    #[test]
    fn test_problematic_nested_if() {
        // Add the current directory to library path for cargo test
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo:rustc-link-search={}/target/debug/deps", manifest_dir);
        
        // Import and test
        use rforth::core::vm::ForthVM;
        
        let mut vm = ForthVM::new_minimal();
        println!("Testing: 1 IF 0 IF 1000 ELSE 1100 THEN 1200 THEN");
        
        match vm.execute_line("1 IF 0 IF 1000 ELSE 1100 THEN 1200 THEN") {
            Ok(()) => {
                println!("Success! Stack: {:?}", vm.stack_contents());
                vm.flush_output();
                println!("Output: {}", vm.get_output());
                
                // Expected: should have 1100 and 1200 on stack
                // Because: 1 is true, so enter first IF
                //         0 is false, so skip 1000, execute 1100 in ELSE
                //         Then execute 1200 after inner THEN
                //         Then reach outer THEN
                assert_eq!(vm.stack_contents(), &[1100, 1200]);
            }
            Err(e) => {
                println!("Error: {:?}", e);
                panic!("Test failed: {:?}", e);
            }
        }
    }
}
