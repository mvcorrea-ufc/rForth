//! Dictionary implementation for Forth word storage and lookup
//!
//! The dictionary is the core data structure that stores all Forth words
//! (functions) and their definitions. It supports both primitive words 
//! (implemented in Rust) and compiled words (defined in Forth).

use crate::{ForthError, ForthResult};
use crate::core::instruction::Instruction;
use heapless::{FnvIndexMap, String, Vec};

/// Maximum number of words in the dictionary  
/// Increased to 64 to accommodate all 54 primitives
pub const MAX_WORDS: usize = 64;

/// Maximum length of a word name
pub const MAX_WORD_NAME: usize = 32;

/// Maximum compiled word length (in instructions)
/// Optimized for complex nested control structures
pub const MAX_COMPILED_LENGTH: usize = 256;

/// Word name type
pub type WordName = String<MAX_WORD_NAME>;

/// Instruction pointer type
pub type InstructionPointer = usize;

/// Primitive function type using trait object to avoid circular dependencies
/// This uses a full path to avoid importing VmInterface directly in this module
pub type PrimitiveFunction = fn(&mut dyn crate::interfaces::VmInterface) -> ForthResult;

/// Word entry types in the dictionary
pub enum WordEntry {
    /// Primitive word implemented in Rust
    Primitive {
        /// Function pointer to the primitive implementation  
        func: PrimitiveFunction,
        /// Whether this word is immediate (executes during compilation)
        immediate: bool,
    },
    /// Compiled word defined in Forth
    Compiled {
        /// List of instruction pointers or literals
        code: Vec<Instruction, MAX_COMPILED_LENGTH>,
        /// Whether this word is immediate
        immediate: bool,
    },
    /// Variable word (allocates memory)
    Variable {
        /// Memory address of the variable
        address: usize,
    },
    /// Constant word (holds a value)
    Constant {
        /// The constant value
        value: i32,
    },
}


/// Dictionary for storing Forth words
pub struct Dictionary {
    /// Map of word names to dictionary indices
    words: FnvIndexMap<WordName, usize, MAX_WORDS>,
    /// Storage for word entries
    entries: Vec<WordEntry, MAX_WORDS>,
    /// Next available dictionary index
    next_index: usize,
}

impl Dictionary {
    /// Create a new empty dictionary
    pub fn new() -> Self {
        Self {
            words: FnvIndexMap::new(),
            entries: Vec::new(),
            next_index: 0,
        }
    }

    /// Add a primitive word to the dictionary
    pub fn add_primitive(
        &mut self,
        name: &str,
        func: PrimitiveFunction,
        immediate: bool,
    ) -> ForthResult {
        let word_name = match String::try_from(name) {
            Ok(name) => name,
            Err(_) => return Err(ForthError::CompileError(
                String::try_from("Word name too long").unwrap()
            ))
        };

        let entry = WordEntry::Primitive { func, immediate };
        self.add_entry(word_name, entry)
    }

    /// Add a compiled word to the dictionary
    pub fn add_compiled(
        &mut self,
        name: &str,
        code: Vec<Instruction, MAX_COMPILED_LENGTH>,
        immediate: bool,
    ) -> ForthResult {
        let word_name = match String::try_from(name) {
            Ok(name) => name,
            Err(_) => return Err(ForthError::CompileError(
                String::try_from("Word name too long").unwrap()
            ))
        };

        let entry = WordEntry::Compiled { code, immediate };
        self.add_entry(word_name, entry)
    }

    /// Add a variable to the dictionary
    pub fn add_variable(&mut self, name: &str, address: usize) -> ForthResult {
        let word_name = match String::try_from(name) {
            Ok(name) => name,
            Err(_) => return Err(ForthError::CompileError(
                String::try_from("Word name too long").unwrap()
            ))
        };

        let entry = WordEntry::Variable { address };
        self.add_entry(word_name, entry)
    }

    /// Add a constant to the dictionary
    pub fn add_constant(&mut self, name: &str, value: i32) -> ForthResult {
        let word_name = match String::try_from(name) {
            Ok(name) => name,
            Err(_) => return Err(ForthError::CompileError(
                String::try_from("Word name too long").unwrap()
            ))
        };

        let entry = WordEntry::Constant { value };
        self.add_entry(word_name, entry)
    }

    /// Add a compiled word to the dictionary
    pub fn add_compiled_word(&mut self, name: String<MAX_WORD_NAME>, code: Vec<Instruction, MAX_COMPILED_LENGTH>) -> ForthResult {
        let entry = WordEntry::Compiled { 
            code,
            immediate: false,
        };
        self.add_entry(name, entry)
    }

    /// Internal method to add an entry to the dictionary
    fn add_entry(&mut self, name: WordName, entry: WordEntry) -> ForthResult {
        if self.entries.len() >= MAX_WORDS {
            return Err(ForthError::OutOfMemory);
        }

        let index = self.next_index;
        
        self.entries.push(entry).map_err(|_| ForthError::OutOfMemory)?;
        self.words.insert(name, index).map_err(|_| ForthError::OutOfMemory)?;
        
        self.next_index += 1;
        Ok(())
    }

    /// Look up a word in the dictionary
    pub fn lookup(&self, name: &str) -> Option<(usize, &WordEntry)> {
        // Convert &str to WordName for lookup
        let word_name = WordName::try_from(name).ok()?;
        self.words.get(&word_name).and_then(|&index| {
            self.entries.get(index).map(|entry| (index, entry))
        })
    }

    /// Get a word entry by index
    pub fn get_entry(&self, index: usize) -> Option<&WordEntry> {
        self.entries.get(index)
    }

    /// Get the number of words in the dictionary
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if the dictionary is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Get all word names (for debugging/inspection)
    pub fn word_names(&self) -> Vec<heapless::String<32>, 256> {
        let mut names = Vec::new();
        for word_name in self.words.keys() {
            if let Ok(name_str) = heapless::String::<32>::try_from(word_name.as_str()) {
                let _ = names.push(name_str); // Ignore if full
            }
        }
        names
    }

    /// Get word count (alias for len())
    pub fn word_count(&self) -> usize {
        self.len()
    }

    /// Get word name by index
    pub fn get_word_name(&self, index: usize) -> Option<&str> {
        for (name, &entry_index) in self.words.iter() {
            if entry_index == index {
                return Some(name.as_str());
            }
        }
        None
    }

    /// Remove a word from the dictionary (used rarely)
    pub fn remove_word(&mut self, name: &str) -> Option<WordEntry> {
        let word_name = WordName::try_from(name).ok()?;
        if let Some(&index) = self.words.get(&word_name) {
            self.words.remove(&word_name);
            // Note: This leaves a hole in the entries array, but that's acceptable
            // for the rare case of word removal. In practice, words are rarely removed.
            self.entries.get(index).cloned()
        } else {
            None
        }
    }

    /// Clear all words from the dictionary
    pub fn clear(&mut self) {
        self.words.clear();
        self.entries.clear();
        self.next_index = 0;
    }
}

// Custom Clone implementation to avoid infinite recursion
impl Clone for WordEntry {
    fn clone(&self) -> Self {
        match self {
            WordEntry::Primitive { func, immediate } => {
                WordEntry::Primitive {
                    func: *func,
                    immediate: *immediate,
                }
            },
            WordEntry::Compiled { code, immediate } => {
                WordEntry::Compiled {
                    code: code.clone(),
                    immediate: *immediate,
                }
            },
            WordEntry::Variable { address } => {
                WordEntry::Variable { address: *address }
            },
            WordEntry::Constant { value } => {
                WordEntry::Constant { value: *value }
            },
        }
    }
}

// Custom Debug implementation to avoid function pointer issues
impl std::fmt::Debug for WordEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WordEntry::Primitive { immediate, .. } => {
                f.debug_struct("Primitive")
                    .field("func", &"<function>")
                    .field("immediate", immediate)
                    .finish()
            },
            WordEntry::Compiled { code, immediate } => {
                f.debug_struct("Compiled")
                    .field("code", code)
                    .field("immediate", immediate)
                    .finish()
            },
            WordEntry::Variable { address } => {
                f.debug_struct("Variable")
                    .field("address", address)
                    .finish()
            },
            WordEntry::Constant { value } => {
                f.debug_struct("Constant")
                    .field("value", value)
                    .finish()
            },
        }
    }
}

// Custom Debug implementation for Dictionary
impl std::fmt::Debug for Dictionary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Dictionary")
            .field("word_count", &self.len())
            .field("next_index", &self.next_index)
            .finish()
    }
}

impl Default for Dictionary {
    fn default() -> Self {
        Self::new()
    }
}

impl WordEntry {
    /// Check if this word is immediate
    pub fn is_immediate(&self) -> bool {
        match self {
            WordEntry::Primitive { immediate, .. } => *immediate,
            WordEntry::Compiled { immediate, .. } => *immediate,
            WordEntry::Variable { .. } => false,
            WordEntry::Constant { .. } => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // test_primitive function removed to eliminate circular dependency

    #[test]
    fn test_dictionary_creation() {
        let dict = Dictionary::new();
        assert!(dict.is_empty());
        assert_eq!(dict.len(), 0);
    }

    #[test]
    fn test_add_primitive_word() {
        use crate::interfaces::VmInterface;
        
        let mut dict = Dictionary::new();
        
        // Add a simple primitive function that doesn't cause circular dependency
        fn test_primitive(_vm: &mut dyn VmInterface) -> crate::ForthResult {
            // Simple test primitive that doesn't do anything complex
            Ok(())
        }
        
        dict.add_primitive("TEST", test_primitive, false).unwrap();
        
        let (index, entry) = dict.lookup("TEST").unwrap();
        match entry {
            WordEntry::Primitive { func: _, immediate } => {
                assert!(!immediate);
            },
            _ => panic!("Expected primitive word"),
        }
        
        // Test that the primitive was added at the correct index
        assert!(dict.get_entry(index).is_some());
        assert_eq!(dict.len(), 1);
    }

    #[test]
    fn test_dictionary_creation_simple() {
        let dict = Dictionary::new();
        assert_eq!(dict.len(), 0);
    }

    #[test]
    fn test_add_variable() {
        let mut dict = Dictionary::new();
        
        dict.add_variable("MY_VAR", 0x1000).unwrap();
        
        let (_, entry) = dict.lookup("MY_VAR").unwrap();
        match entry {
            WordEntry::Variable { address } => assert_eq!(*address, 0x1000),
            _ => panic!("Expected variable word"),
        }
    }

    #[test]
    fn test_word_lookup() {
        use crate::interfaces::VmInterface;
        
        let mut dict = Dictionary::new();
        
        // Add multiple test entries without using ForthVM
        fn add_primitive(_vm: &mut dyn VmInterface) -> crate::ForthResult {
            Ok(())
        }
        
        fn drop_primitive(_vm: &mut dyn VmInterface) -> crate::ForthResult {
            Ok(())
        }
        
        dict.add_primitive("+", add_primitive, false).unwrap();
        dict.add_primitive("DROP", drop_primitive, false).unwrap();
        dict.add_constant("FORTYTWO", 42).unwrap();
        
        // Test successful lookups
        assert!(dict.lookup("+").is_some());
        assert!(dict.lookup("DROP").is_some());
        assert!(dict.lookup("FORTYTWO").is_some());
        
        // Test failed lookup
        assert!(dict.lookup("NONEXISTENT").is_none());
        
        // Test that lookups return correct entries
        let (_, entry) = dict.lookup("FORTYTWO").unwrap();
        match entry {
            WordEntry::Constant { value } => assert_eq!(*value, 42),
            _ => panic!("Expected constant word"),
        }
        
        // Test dictionary size
        assert_eq!(dict.len(), 3);
    }

    #[test]
    fn test_compiled_word() {
        let mut dict = Dictionary::new();
        let mut code = Vec::new();
        
        code.push(Instruction::Literal(42)).unwrap();
        code.push(Instruction::Return).unwrap();
        
        dict.add_compiled("FORTYTWO", code, false).unwrap();
        
        let (_, entry) = dict.lookup("FORTYTWO").unwrap();
        match entry {
            WordEntry::Compiled { code, immediate } => {
                assert!(!immediate);
                assert_eq!(code.len(), 2);
                match code[0] {
                    Instruction::Literal(val) => assert_eq!(val, 42),
                    _ => panic!("Expected literal instruction"),
                }
            },
            _ => panic!("Expected compiled word"),
        }
    }

    #[test] 
    fn test_word_names() {
        let mut dict = Dictionary::new();
        
        // Only test with constants and compiled words to avoid circular dependency
        dict.add_constant("GAMMA", 123).unwrap();
        
        let names = dict.word_names();
        assert_eq!(names.len(), 1);
        assert!(names.iter().any(|s| s.as_str() == "GAMMA"));
    }

    #[test]
    fn test_dictionary_clear() {
        let mut dict = Dictionary::new();
        
        // Only test with constants to avoid circular dependency  
        dict.add_constant("CONST1", 42).unwrap();
        
        assert_eq!(dict.len(), 1);
        
        dict.clear();
        
        assert!(dict.is_empty());
        assert_eq!(dict.len(), 0);
        assert!(dict.lookup("CONST1").is_none());
    }

    #[test] 
    fn test_word_name_too_long() {
        let mut dict = Dictionary::new();
        
        let long_name = "A".repeat(MAX_WORD_NAME + 1);
        // Test with add_constant instead of add_primitive to avoid circular dependency
        let result = dict.add_constant(&long_name, 42);
        
        assert!(result.is_err());
        match result.unwrap_err() {
            ForthError::CompileError(_) => {},
            _ => panic!("Expected compile error"),
        }
    }
}
