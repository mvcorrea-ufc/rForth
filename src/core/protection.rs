//! Comprehensive protection system for rForth execution safety
//!
//! This module provides multiple layers of protection against resource exhaustion,
//! infinite loops, stack overflow, and other safety issues that could make the
//! system unstable in production environments.
//!
//! # Protection Categories
//!
//! 1. **Stack Protection**: Prevents overflow of all stack types
//! 2. **Execution Timeouts**: Limits CPU time and instruction count
//! 3. **Resource Monitoring**: Tracks memory and performance metrics
//! 4. **Early Warning**: Provides alerts before limits are reached

use crate::{ForthError, ForthResult};
use heapless::String;

/// Configuration for all protection mechanisms
#[derive(Debug, Clone)]
pub struct ProtectionConfig {
    /// Stack protection settings
    pub stack_protection: StackProtectionConfig,
    /// Execution timeout settings
    pub execution_timeout: ExecutionTimeoutConfig,
    /// Resource monitoring settings
    pub resource_monitoring: ResourceMonitoringConfig,
    /// Whether protection is enabled
    pub enabled: bool,
}

/// Stack protection configuration
#[derive(Debug, Clone)]
pub struct StackProtectionConfig {
    /// Maximum data stack depth
    pub max_data_stack_depth: usize,
    /// Maximum return stack depth
    pub max_return_stack_depth: usize,
    /// Maximum control stack depth (for IF/LOOP nesting)
    pub max_control_stack_depth: usize,
    /// Maximum call stack depth (for word calls)
    pub max_call_stack_depth: usize,
    /// Warning threshold as percentage of maximum (e.g., 80 = warn at 80%)
    pub warning_threshold_percent: usize,
    /// Whether to enable early warnings
    pub early_warnings: bool,
}

/// Execution timeout configuration
#[derive(Debug, Clone)]
pub struct ExecutionTimeoutConfig {
    /// Maximum instructions per execution (0 = unlimited)
    pub max_instructions: u64,
    /// Maximum wall clock time in milliseconds (0 = unlimited)
    pub max_wall_time_ms: u64,
    /// Whether to track instruction counts
    pub track_instructions: bool,
    /// Whether to track wall clock time
    pub track_wall_time: bool,
}

/// Resource monitoring configuration
#[derive(Debug, Clone)]
pub struct ResourceMonitoringConfig {
    /// Whether to monitor memory usage
    pub monitor_memory: bool,
    /// Whether to monitor performance metrics
    pub monitor_performance: bool,
    /// Interval for resource checks (in instructions)
    pub check_interval: u64,
}

/// Protection runtime state and monitoring
#[derive(Debug)]
pub struct ProtectionState {
    /// Current instruction count
    pub instruction_count: u64,
    /// Execution start time
    pub start_time: Option<u64>, // Would use std::time::Instant in std environment
    /// Maximum depths reached
    pub max_depths: MaxDepthsReached,
    /// Protection config
    pub config: ProtectionConfig,
    /// Last resource check instruction count
    pub last_check: u64,
}

/// Maximum depths reached during execution
#[derive(Debug, Default, Clone)]
pub struct MaxDepthsReached {
    /// Maximum data stack depth reached
    pub data_stack: usize,
    /// Maximum return stack depth reached
    pub return_stack: usize,
    /// Maximum control stack depth reached
    pub control_stack: usize,
    /// Maximum call stack depth reached
    pub call_stack: usize,
}

impl ProtectionConfig {
    /// Create configuration for development/testing (permissive limits)
    pub fn development() -> Self {
        Self {
            stack_protection: StackProtectionConfig {
                max_data_stack_depth: 128,
                max_return_stack_depth: 64,
                max_control_stack_depth: 32,
                max_call_stack_depth: 32,
                warning_threshold_percent: 90,
                early_warnings: true,
            },
            execution_timeout: ExecutionTimeoutConfig {
                max_instructions: 1_000_000,
                max_wall_time_ms: 10_000, // 10 seconds
                track_instructions: true,
                track_wall_time: true,
            },
            resource_monitoring: ResourceMonitoringConfig {
                monitor_memory: true,
                monitor_performance: true,
                check_interval: 1000,
            },
            enabled: true,
        }
    }
    
    /// Create configuration for production (strict limits)
    pub fn production() -> Self {
        Self {
            stack_protection: StackProtectionConfig {
                max_data_stack_depth: 64,
                max_return_stack_depth: 32,
                max_control_stack_depth: 16,
                max_call_stack_depth: 16,
                warning_threshold_percent: 80,
                early_warnings: true,
            },
            execution_timeout: ExecutionTimeoutConfig {
                max_instructions: 100_000,
                max_wall_time_ms: 1_000, // 1 second
                track_instructions: true,
                track_wall_time: true,
            },
            resource_monitoring: ResourceMonitoringConfig {
                monitor_memory: true,
                monitor_performance: true,
                check_interval: 100,
            },
            enabled: true,
        }
    }
    
    /// Create configuration for embedded systems (minimal resource usage)
    pub fn embedded() -> Self {
        Self {
            stack_protection: StackProtectionConfig {
                max_data_stack_depth: 32,
                max_return_stack_depth: 16,
                max_control_stack_depth: 8,
                max_call_stack_depth: 8,
                warning_threshold_percent: 85,
                early_warnings: false, // Save memory
            },
            execution_timeout: ExecutionTimeoutConfig {
                max_instructions: 10_000,
                max_wall_time_ms: 100,
                track_instructions: true,
                track_wall_time: false, // Save CPU cycles
            },
            resource_monitoring: ResourceMonitoringConfig {
                monitor_memory: false, // Save overhead
                monitor_performance: false,
                check_interval: 500,
            },
            enabled: true,
        }
    }
    
    /// Create configuration with protections disabled (for trusted code)
    pub fn disabled() -> Self {
        Self {
            stack_protection: StackProtectionConfig {
                max_data_stack_depth: usize::MAX,
                max_return_stack_depth: usize::MAX,
                max_control_stack_depth: usize::MAX,
                max_call_stack_depth: usize::MAX,
                warning_threshold_percent: 100,
                early_warnings: false,
            },
            execution_timeout: ExecutionTimeoutConfig {
                max_instructions: 0, // Unlimited
                max_wall_time_ms: 0, // Unlimited
                track_instructions: false,
                track_wall_time: false,
            },
            resource_monitoring: ResourceMonitoringConfig {
                monitor_memory: false,
                monitor_performance: false,
                check_interval: u64::MAX,
            },
            enabled: false,
        }
    }
}

impl ProtectionState {
    /// Create new protection state with given config
    pub fn new(config: ProtectionConfig) -> Self {
        Self {
            instruction_count: 0,
            start_time: None,
            max_depths: MaxDepthsReached::default(),
            config,
            last_check: 0,
        }
    }
    
    /// Start execution timing
    pub fn start_execution(&mut self) {
        self.instruction_count = 0;
        self.start_time = Some(self.get_current_time_ms());
        self.max_depths = MaxDepthsReached::default();
        self.last_check = 0;
    }
    
    /// Check if instruction count limit exceeded
    pub fn check_instruction_limit(&mut self) -> ForthResult {
        if !self.config.enabled || !self.config.execution_timeout.track_instructions {
            return Ok(());
        }
        
        self.instruction_count += 1;
        
        if self.config.execution_timeout.max_instructions > 0 && 
           self.instruction_count > self.config.execution_timeout.max_instructions {
            return Err(ForthError::InstructionCountExceeded {
                executed: self.instruction_count,
                limit: self.config.execution_timeout.max_instructions,
            });
        }
        
        Ok(())
    }
    
    /// Check if wall clock time limit exceeded
    pub fn check_time_limit(&self) -> ForthResult {
        if !self.config.enabled || !self.config.execution_timeout.track_wall_time {
            return Ok(());
        }
        
        if let Some(start_time) = self.start_time {
            let elapsed = self.get_current_time_ms() - start_time;
            
            if self.config.execution_timeout.max_wall_time_ms > 0 && 
               elapsed > self.config.execution_timeout.max_wall_time_ms {
                return Err(ForthError::WallClockTimeExceeded {
                    elapsed_ms: elapsed,
                    limit_ms: self.config.execution_timeout.max_wall_time_ms,
                });
            }
        }
        
        Ok(())
    }
    
    /// Check stack depth protection
    pub fn check_stack_depth(&mut self, stack_type: StackType, current_depth: usize) -> ForthResult {
        if !self.config.enabled {
            return Ok(());
        }
        
        let (max_depth, _current_max) = match stack_type {
            StackType::Data => {
                self.max_depths.data_stack = self.max_depths.data_stack.max(current_depth);
                (self.config.stack_protection.max_data_stack_depth, &mut self.max_depths.data_stack)
            }
            StackType::Return => {
                self.max_depths.return_stack = self.max_depths.return_stack.max(current_depth);
                (self.config.stack_protection.max_return_stack_depth, &mut self.max_depths.return_stack)
            }
            StackType::Control => {
                self.max_depths.control_stack = self.max_depths.control_stack.max(current_depth);
                (self.config.stack_protection.max_control_stack_depth, &mut self.max_depths.control_stack)
            }
            StackType::Call => {
                self.max_depths.call_stack = self.max_depths.call_stack.max(current_depth);
                (self.config.stack_protection.max_call_stack_depth, &mut self.max_depths.call_stack)
            }
        };
        
        // Check overflow
        if current_depth >= max_depth {
            return match stack_type {
                StackType::Control => Err(ForthError::ControlStackOverflow {
                    depth: current_depth,
                    limit: max_depth,
                }),
                StackType::Call => Err(ForthError::CallStackOverflow {
                    depth: current_depth,
                    limit: max_depth,
                }),
                _ => Err(ForthError::StackOverflow),
            };
        }
        
        // Check early warning
        if self.config.stack_protection.early_warnings {
            let warning_threshold = (max_depth * self.config.stack_protection.warning_threshold_percent) / 100;
            if current_depth >= warning_threshold {
                let warning_msg = String::try_from(
                    match stack_type {
                        StackType::Data => "Data stack approaching limit",
                        StackType::Return => "Return stack approaching limit", 
                        StackType::Control => "Control stack approaching limit",
                        StackType::Call => "Call stack approaching limit",
                    }
                ).unwrap_or_default();
                
                return Err(ForthError::ResourceWarning(warning_msg));
            }
        }
        
        Ok(())
    }
    
    /// Perform periodic resource monitoring check
    pub fn periodic_check(&mut self) -> ForthResult {
        if !self.config.enabled {
            return Ok(());
        }
        
        // Check if it's time for periodic monitoring
        if self.instruction_count - self.last_check >= self.config.resource_monitoring.check_interval {
            self.last_check = self.instruction_count;
            
            // Check time limit
            self.check_time_limit()?;
            
            // Additional resource monitoring could go here
            if self.config.resource_monitoring.monitor_memory {
                // Memory monitoring implementation would go here
                // For embedded systems, this might check heap usage
            }
            
            if self.config.resource_monitoring.monitor_performance {
                // Performance monitoring implementation would go here
                // This might track execution statistics
            }
        }
        
        Ok(())
    }
    
    /// Get execution statistics
    pub fn get_stats(&self) -> ExecutionStats {
        let elapsed_ms = if let Some(start_time) = self.start_time {
            self.get_current_time_ms() - start_time
        } else {
            0
        };
        
        ExecutionStats {
            instruction_count: self.instruction_count,
            elapsed_ms,
            max_depths: self.max_depths.clone(),
            protection_enabled: self.config.enabled,
        }
    }
    
    /// Reset all counters and state
    pub fn reset(&mut self) {
        self.instruction_count = 0;
        self.start_time = None;
        self.max_depths = MaxDepthsReached::default();
        self.last_check = 0;
    }
    
    /// Get current time in milliseconds
    /// 
    /// In a std environment, this would use std::time::Instant
    /// For no_std embedded systems, this might use a hardware timer
    fn get_current_time_ms(&self) -> u64 {
        // Placeholder implementation for no_std compatibility
        // In real implementation, this would interface with system timer
        
        // Check if we're in a std environment at runtime
        // This is a simple approach that works for testing
        #[cfg(any(test, feature = "std"))]
        {
            // For testing and std environments, use a simple counter
            // In production, this would use proper system timers
            use core::sync::atomic::{AtomicU64, Ordering};
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            COUNTER.fetch_add(1, Ordering::Relaxed)
        }
        #[cfg(not(any(test, feature = "std")))]
        {
            // For embedded systems, would use hardware timer
            // This is a placeholder that returns 0 (disables time-based checks)
            0
        }
    }
}

/// Stack types for protection monitoring
#[derive(Debug, Clone, Copy)]
pub enum StackType {
    /// Data stack (parameter stack)
    Data,
    /// Return stack
    Return,
    /// Control structure stack (IF/LOOP nesting)
    Control,
    /// Call stack (word invocations)
    Call,
}

/// Execution statistics
#[derive(Debug, Clone)]
pub struct ExecutionStats {
    /// Total instructions executed
    pub instruction_count: u64,
    /// Total elapsed time in milliseconds
    pub elapsed_ms: u64,
    /// Maximum stack depths reached
    pub max_depths: MaxDepthsReached,
    /// Whether protection was enabled
    pub protection_enabled: bool,
}

impl ExecutionStats {
    /// Calculate instructions per second
    pub fn instructions_per_second(&self) -> f32 {
        if self.elapsed_ms > 0 {
            (self.instruction_count as f32) / (self.elapsed_ms as f32 / 1000.0)
        } else {
            0.0
        }
    }
    
    /// Check if any stack approached its limit (>50% usage)
    pub fn has_high_stack_usage(&self, config: &ProtectionConfig) -> bool {
        let data_usage = (self.max_depths.data_stack * 100) / config.stack_protection.max_data_stack_depth;
        let return_usage = (self.max_depths.return_stack * 100) / config.stack_protection.max_return_stack_depth;
        let control_usage = (self.max_depths.control_stack * 100) / config.stack_protection.max_control_stack_depth;
        let call_usage = (self.max_depths.call_stack * 100) / config.stack_protection.max_call_stack_depth;
        
        data_usage > 50 || return_usage > 50 || control_usage > 50 || call_usage > 50
    }
}

/// Helper macro for checking stack protection
#[macro_export]
macro_rules! check_stack_protection {
    ($protection:expr, $stack_type:expr, $depth:expr) => {
        if let Err(e) = $protection.check_stack_depth($stack_type, $depth) {
            match e {
                ForthError::ResourceWarning(_) => {
                    // Log warning but continue execution
                    #[cfg(feature = "std")]
                    eprintln!("Warning: {}", e);
                }
                _ => return Err(e),
            }
        }
    };
}

/// Helper macro for checking instruction limits
#[macro_export]
macro_rules! check_instruction_limit {
    ($protection:expr) => {
        $protection.check_instruction_limit()?;
        if $protection.instruction_count % $protection.config.resource_monitoring.check_interval == 0 {
            $protection.periodic_check()?;
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_protection_config_presets() {
        let dev = ProtectionConfig::development();
        assert!(dev.enabled);
        assert!(dev.stack_protection.max_data_stack_depth > 64);
        
        let prod = ProtectionConfig::production();
        assert!(prod.enabled);
        assert!(prod.execution_timeout.max_instructions < dev.execution_timeout.max_instructions);
        
        let embedded = ProtectionConfig::embedded();
        assert!(embedded.enabled);
        assert!(embedded.stack_protection.max_data_stack_depth < prod.stack_protection.max_data_stack_depth);
        
        let disabled = ProtectionConfig::disabled();
        assert!(!disabled.enabled);
    }
    
    #[test]
    fn test_protection_state_instruction_counting() {
        let mut state = ProtectionState::new(ProtectionConfig::development());
        state.start_execution();
        
        // Should not error under limit
        for _ in 0..100 {
            assert!(state.check_instruction_limit().is_ok());
        }
        assert_eq!(state.instruction_count, 100);
    }
    
    #[test]
    fn test_stack_depth_protection() {
        let mut state = ProtectionState::new(ProtectionConfig::embedded());
        
        // Should work under limit
        assert!(state.check_stack_depth(StackType::Data, 10).is_ok());
        
        // Should fail at limit
        let result = state.check_stack_depth(StackType::Data, 32);
        assert!(matches!(result, Err(ForthError::StackOverflow)));
    }
    
    #[test]
    fn test_execution_stats() {
        let config = ProtectionConfig::development();
        let mut state = ProtectionState::new(config.clone());
        state.start_execution();
        
        // Simulate some execution
        state.instruction_count = 1000;
        state.max_depths.data_stack = 20;
        
        let stats = state.get_stats();
        assert_eq!(stats.instruction_count, 1000);
        assert_eq!(stats.max_depths.data_stack, 20);
        assert!(!stats.has_high_stack_usage(&config));
    }
}