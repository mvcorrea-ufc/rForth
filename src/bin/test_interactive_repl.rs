//! Test interactive REPL functionality

use rforth::core::vm::ForthVM;
use rforth::core::primitives::init_primitives;
use rforth::hal::{init_hal, InteractiveHAL};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing Interactive REPL functionality...\n");
    
    let mut vm = ForthVM::new_minimal();
    init_primitives(&mut vm)?;
    
    let mut hal = init_hal();
    hal.init()?;
    
    println!("Platform: {}", hal.platform_name());
    
    // Test the interactive HAL directly
    #[cfg(feature = "interactive")]
    {
        let interactive_hal = hal.as_any_mut().downcast_mut::<rforth::hal::interactive::InteractiveHAL>();
        if let Some(interactive_hal) = interactive_hal {
            println!("Interactive HAL is available");
            
            // Test basic functionality
            match interactive_hal.read_line_interactive("test> ") {
                Ok(Some(line)) => {
                    println!("Read line: '{}'", line);
                    println!("Line length: {}", line.len());
                    println!("Bytes: {:?}", line.as_bytes());
                }
                Ok(None) => {
                    println!("No input (Ctrl-C or Ctrl-D)");
                }
                Err(e) => {
                    println!("Error reading line: {}", e);
                }
            }
        } else {
            println!("Interactive HAL not available - using native HAL");
        }
    }
    
    #[cfg(not(feature = "interactive"))]
    {
        println!("Interactive feature not enabled");
    }
    
    Ok(())
}