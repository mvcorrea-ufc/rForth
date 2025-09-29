//! Stack implementation for Forth virtual machine
//!
//! Forth uses two stacks:
//! - Data stack (parameter stack): for passing data between words
//! - Return stack: for subroutine calls and loop control

use crate::{ForthError, ForthResult};
use heapless::Vec;
use super::protection::{ProtectionState, StackType};

/// Default stack size for embedded systems
pub const DEFAULT_STACK_SIZE: usize = 32;

/// Data stack for Forth operations
/// 
/// The data stack is the primary mechanism for passing parameters between
/// Forth words. It operates in Last-In-First-Out (LIFO) order.
#[derive(Debug, Clone)]
pub struct DataStack<const N: usize = DEFAULT_STACK_SIZE> {
    stack: Vec<i32, N>,
}

impl<const N: usize> DataStack<N> {
    /// Create a new empty data stack
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
        }
    }

    /// Push a value onto the stack
    pub fn push(&mut self, value: i32) -> ForthResult {
        self.stack.push(value).map_err(|_| ForthError::StackOverflow)
    }
    
    /// Push a value onto the stack with protection monitoring
    pub fn push_protected(&mut self, value: i32, protection: &mut ProtectionState) -> ForthResult {
        // Check protection before push
        protection.check_stack_depth(StackType::Data, self.stack.len() + 1)?;
        self.stack.push(value).map_err(|_| ForthError::StackOverflow)
    }

    /// Pop a value from the stack
    pub fn pop(&mut self) -> ForthResult<i32> {
        self.stack.pop().ok_or(ForthError::StackUnderflow)
    }

    /// Peek at the top value without removing it
    pub fn peek(&self) -> ForthResult<i32> {
        self.stack.last().copied().ok_or(ForthError::StackUnderflow)
    }

    /// Get the current stack depth
    pub fn depth(&self) -> usize {
        self.stack.len()
    }
    
    /// Get the maximum capacity of this stack
    pub fn capacity(&self) -> usize {
        N
    }
    
    /// Get remaining capacity
    pub fn remaining_capacity(&self) -> usize {
        N - self.stack.len()
    }
    
    /// Check if stack is approaching capacity
    pub fn is_approaching_limit(&self, threshold_percent: usize) -> bool {
        let usage_percent = (self.stack.len() * 100) / N;
        usage_percent >= threshold_percent
    }

    /// Check if the stack is empty
    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }

    /// Clear all values from the stack
    pub fn clear(&mut self) {
        self.stack.clear();
    }

    /// Duplicate the top stack item (DUP)
    pub fn dup(&mut self) -> ForthResult {
        let top = self.peek()?;
        self.push(top)
    }

    /// Swap the top two stack items (SWAP)
    pub fn swap(&mut self) -> ForthResult {
        if self.stack.len() < 2 {
            return Err(ForthError::StackUnderflow);
        }
        let len = self.stack.len();
        self.stack.swap(len - 1, len - 2);
        Ok(())
    }

    /// Rotate the top three stack items (ROT)
    /// ( n1 n2 n3 -- n2 n3 n1 )
    pub fn rot(&mut self) -> ForthResult {
        if self.stack.len() < 3 {
            return Err(ForthError::StackUnderflow);
        }
        let n3 = self.pop()?;
        let n2 = self.pop()?;
        let n1 = self.pop()?;
        self.push(n2)?;
        self.push(n3)?;
        self.push(n1)
    }

    /// Drop the top stack item (DROP)
    pub fn drop(&mut self) -> ForthResult {
        self.pop().map(|_| ())
    }

    /// Copy the second stack item to top (OVER)
    /// ( n1 n2 -- n1 n2 n1 )
    pub fn over(&mut self) -> ForthResult {
        if self.stack.len() < 2 {
            return Err(ForthError::StackUnderflow);
        }
        let second = self.stack[self.stack.len() - 2];
        self.push(second)
    }

    /// Get stack contents as slice for debugging
    pub fn as_slice(&self) -> &[i32] {
        &self.stack
    }

    /// Arithmetic operations
    
    /// Add top two stack items (+ operation)
    pub fn add(&mut self) -> ForthResult {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(a.wrapping_add(b))
    }

    /// Subtract top two stack items (- operation)  
    pub fn sub(&mut self) -> ForthResult {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(a.wrapping_sub(b))
    }

    /// Multiply top two stack items (* operation)
    pub fn mul(&mut self) -> ForthResult {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(a.wrapping_mul(b))
    }

    /// Divide top two stack items (/ operation)
    pub fn div(&mut self) -> ForthResult {
        let b = self.pop()?;
        let a = self.pop()?;
        if b == 0 {
            return Err(ForthError::DivisionByZero);
        }
        self.push(a / b)
    }

    /// Modulo operation (MOD)
    pub fn modulo(&mut self) -> ForthResult {
        let b = self.pop()?;
        let a = self.pop()?;
        if b == 0 {
            return Err(ForthError::DivisionByZero);
        }
        self.push(a % b)
    }

    /// Logical operations
    
    /// Logical AND
    pub fn and(&mut self) -> ForthResult {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(if a != 0 && b != 0 { -1 } else { 0 })
    }

    /// Logical OR
    pub fn or(&mut self) -> ForthResult {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(if a != 0 || b != 0 { -1 } else { 0 })
    }

    /// Logical NOT
    pub fn not(&mut self) -> ForthResult {
        let a = self.pop()?;
        self.push(if a == 0 { -1 } else { 0 })
    }

    /// Comparison operations
    
    /// Equal comparison (=)
    pub fn equals(&mut self) -> ForthResult {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(if a == b { -1 } else { 0 })
    }

    /// Less than comparison (<)
    pub fn less_than(&mut self) -> ForthResult {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(if a < b { -1 } else { 0 })
    }

    /// Greater than comparison (>)
    pub fn greater_than(&mut self) -> ForthResult {
        let b = self.pop()?;
        let a = self.pop()?;
        self.push(if a > b { -1 } else { 0 })
    }

    /// Get stack contents for debugging
    pub fn contents(&self) -> Vec<i32, 64> {
        let mut result = Vec::new();
        for &item in &self.stack {
            let _ = result.push(item); // Ignore if full
        }
        result
    }
}

impl<const N: usize> Default for DataStack<N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Return stack for subroutine calls and control structures
#[derive(Debug, Clone)]
pub struct ReturnStack<const N: usize = 16> {
    stack: Vec<usize, N>,
}

impl<const N: usize> ReturnStack<N> {
    /// Create a new empty return stack
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
        }
    }

    /// Push a return address onto the stack
    pub fn push(&mut self, addr: usize) -> ForthResult {
        self.stack.push(addr).map_err(|_| ForthError::StackOverflow)
    }
    
    /// Push a return address onto the stack with protection monitoring
    pub fn push_protected(&mut self, addr: usize, protection: &mut ProtectionState) -> ForthResult {
        // Check protection before push
        protection.check_stack_depth(StackType::Return, self.stack.len() + 1)?;
        self.stack.push(addr).map_err(|_| ForthError::StackOverflow)
    }

    /// Pop a return address from the stack
    pub fn pop(&mut self) -> ForthResult<usize> {
        self.stack.pop().ok_or(ForthError::StackUnderflow)
    }

    /// Get the current stack depth
    pub fn depth(&self) -> usize {
        self.stack.len()
    }
    
    /// Get the maximum capacity of this stack
    pub fn capacity(&self) -> usize {
        N
    }
    
    /// Get remaining capacity
    pub fn remaining_capacity(&self) -> usize {
        N - self.stack.len()
    }
    
    /// Check if stack is approaching capacity
    pub fn is_approaching_limit(&self, threshold_percent: usize) -> bool {
        let usage_percent = (self.stack.len() * 100) / N;
        usage_percent >= threshold_percent
    }

    /// Check if the stack is empty
    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }

    /// Clear the return stack
    pub fn clear(&mut self) {
        self.stack.clear();
    }
}

impl<const N: usize> Default for ReturnStack<N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_stack_basic_ops() {
        let mut stack = DataStack::<8>::new();
        
        assert!(stack.is_empty());
        assert_eq!(stack.depth(), 0);
        
        stack.push(42).unwrap();
        assert_eq!(stack.depth(), 1);
        assert_eq!(stack.peek().unwrap(), 42);
        
        stack.push(84).unwrap();
        assert_eq!(stack.depth(), 2);
        assert_eq!(stack.peek().unwrap(), 84);
        
        let val = stack.pop().unwrap();
        assert_eq!(val, 84);
        assert_eq!(stack.depth(), 1);
    }

    #[test]
    fn test_stack_manipulation() {
        let mut stack = DataStack::<8>::new();
        
        stack.push(1).unwrap();
        stack.push(2).unwrap();
        stack.dup().unwrap(); // [1, 2, 2]
        
        assert_eq!(stack.as_slice(), &[1, 2, 2]);
        
        stack.swap().unwrap(); // [1, 2, 2]
        assert_eq!(stack.as_slice(), &[1, 2, 2]);
        
        stack.drop().unwrap(); // [1, 2]
        assert_eq!(stack.as_slice(), &[1, 2]);
    }

    #[test]
    fn test_arithmetic() {
        let mut stack = DataStack::<8>::new();
        
        stack.push(5).unwrap();
        stack.push(3).unwrap();
        stack.add().unwrap();
        assert_eq!(stack.pop().unwrap(), 8);
        
        stack.push(10).unwrap();
        stack.push(3).unwrap();
        stack.sub().unwrap();
        assert_eq!(stack.pop().unwrap(), 7);
        
        stack.push(4).unwrap();
        stack.push(6).unwrap();
        stack.mul().unwrap();
        assert_eq!(stack.pop().unwrap(), 24);
        
        stack.push(15).unwrap();
        stack.push(3).unwrap();
        stack.div().unwrap();
        assert_eq!(stack.pop().unwrap(), 5);
    }

    #[test]
    fn test_stack_underflow() {
        let mut stack = DataStack::<8>::new();
        
        assert_eq!(stack.pop(), Err(ForthError::StackUnderflow));
        assert_eq!(stack.peek(), Err(ForthError::StackUnderflow));
        assert_eq!(stack.dup(), Err(ForthError::StackUnderflow));
        assert_eq!(stack.swap(), Err(ForthError::StackUnderflow));
    }

    #[test]
    fn test_stack_overflow() {
        let mut stack = DataStack::<2>::new();
        
        stack.push(1).unwrap();
        stack.push(2).unwrap();
        assert_eq!(stack.push(3), Err(ForthError::StackOverflow));
    }

    #[test]
    fn test_division_by_zero() {
        let mut stack = DataStack::<8>::new();
        
        stack.push(10).unwrap();
        stack.push(0).unwrap();
        assert_eq!(stack.div(), Err(ForthError::DivisionByZero));
    }

    #[test]
    fn test_logical_operations() {
        let mut stack = DataStack::<8>::new();
        
        // Test AND
        stack.push(-1).unwrap(); // true
        stack.push(0).unwrap();  // false
        stack.and().unwrap();
        assert_eq!(stack.pop().unwrap(), 0); // false
        
        // Test OR  
        stack.push(-1).unwrap(); // true
        stack.push(0).unwrap();  // false
        stack.or().unwrap();
        assert_eq!(stack.pop().unwrap(), -1); // true
        
        // Test NOT
        stack.push(0).unwrap();  // false
        stack.not().unwrap();
        assert_eq!(stack.pop().unwrap(), -1); // true
    }

    #[test]
    fn test_comparison_operations() {
        let mut stack = DataStack::<8>::new();
        
        // Test equals
        stack.push(5).unwrap();
        stack.push(5).unwrap();
        stack.equals().unwrap();
        assert_eq!(stack.pop().unwrap(), -1); // true
        
        // Test less than
        stack.push(3).unwrap();
        stack.push(5).unwrap();
        stack.less_than().unwrap();
        assert_eq!(stack.pop().unwrap(), -1); // true
        
        // Test greater than
        stack.push(7).unwrap();
        stack.push(3).unwrap();
        stack.greater_than().unwrap();
        assert_eq!(stack.pop().unwrap(), -1); // true
    }

    #[test]
    fn test_return_stack() {
        let mut rstack = ReturnStack::<4>::new();
        
        assert!(rstack.is_empty());
        
        rstack.push(100).unwrap();
        rstack.push(200).unwrap();
        assert_eq!(rstack.depth(), 2);
        
        assert_eq!(rstack.pop().unwrap(), 200);
        assert_eq!(rstack.pop().unwrap(), 100);
        assert!(rstack.is_empty());
    }
}
