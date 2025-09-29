//! Interactive HAL implementation using rustyline for enhanced REPL features

#[cfg(feature = "interactive")]
use crate::ForthResult;
#[cfg(feature = "interactive")]
use crate::hal::PlatformHAL;
#[cfg(feature = "interactive")]
use heapless::String;
#[cfg(feature = "interactive")]
use rustyline::{Editor, Config, CompletionType, EditMode};
#[cfg(feature = "interactive")]
use rustyline::completion::{Completer, FilenameCompleter, Pair};
#[cfg(feature = "interactive")]
use rustyline::highlight::{Highlighter, MatchingBracketHighlighter};
#[cfg(feature = "interactive")]
use rustyline::hint::{Hinter, HistoryHinter};
#[cfg(feature = "interactive")]
use rustyline::validate::{Validator, MatchingBracketValidator};
#[cfg(feature = "interactive")]
use rustyline::{Context, Result as RustyResult};
#[cfg(feature = "interactive")]
use rustyline::history::DefaultHistory;
#[cfg(feature = "interactive")]
use std::borrow::Cow::{self, Borrowed, Owned};
#[cfg(feature = "interactive")]
use std::path::PathBuf;
#[cfg(feature = "interactive")]
use std::sync::{Arc, Mutex};

#[cfg(feature = "interactive")]
/// Interactive HAL with rustyline support
pub struct InteractiveHAL {
    /// Rustyline editor
    editor: Editor<ForthHelper, DefaultHistory>,
    /// History file path
    history_file: PathBuf,
    /// Base HAL for platform functionality
    native_hal: crate::hal::native::NativeHAL,
    /// Cached dictionary words for completion
    completion_words: Vec<std::string::String>,
}

#[cfg(feature = "interactive")]
/// Helper struct for rustyline features
pub struct ForthHelper {
    completer: FilenameCompleter,
    highlighter: MatchingBracketHighlighter,
    validator: MatchingBracketValidator,
    hinter: HistoryHinter,
    colored_prompt: std::string::String,
    /// Cached words for completion
    cached_words: Arc<Mutex<Vec<std::string::String>>>,
}

#[cfg(feature = "interactive")]
impl ForthHelper {
    fn new() -> Self {
        Self {
            completer: FilenameCompleter::new(),
            highlighter: MatchingBracketHighlighter::new(),
            validator: MatchingBracketValidator::new(),
            hinter: HistoryHinter::new(),
            colored_prompt: "".to_owned(),
            cached_words: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn update_cached_words(&mut self, words: Vec<std::string::String>) {
        let mut cached = self.cached_words.lock().unwrap();
        *cached = words;
    }
}

#[cfg(feature = "interactive")]
impl Completer for ForthHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> RustyResult<(usize, Vec<Pair>)> {
        // Find the start of the current word
        let start = line[..pos].rfind(' ').map(|i| i + 1).unwrap_or(0);
        let current_word = &line[start..pos];
        
        if current_word.is_empty() {
            return Ok((start, Vec::new()));
        }

        // Try to complete using cached Forth words
        if let Ok(cached_words) = self.cached_words.lock() {
            let mut candidates = Vec::new();
            let current_upper = current_word.to_uppercase();
            
            for word in cached_words.iter() {
                if word.to_uppercase().starts_with(&current_upper) {
                    candidates.push(Pair {
                        display: word.clone(),
                        replacement: word.clone(),
                    });
                }
            }
            
            if !candidates.is_empty() {
                return Ok((start, candidates));
            }
        }

        // Fallback to filename completion if no Forth words match
        self.completer.complete(line, pos, _ctx)
    }
}

#[cfg(feature = "interactive")]
impl Hinter for ForthHelper {
    type Hint = std::string::String;

    fn hint(&self, line: &str, pos: usize, ctx: &Context<'_>) -> Option<std::string::String> {
        self.hinter.hint(line, pos, ctx)
    }
}

#[cfg(feature = "interactive")]
impl Highlighter for ForthHelper {
    fn highlight_prompt<'b, 's: 'b, 'p: 'b>(
        &'s self,
        prompt: &'p str,
        default: bool,
    ) -> Cow<'b, str> {
        if default {
            Borrowed(&self.colored_prompt)
        } else {
            Borrowed(prompt)
        }
    }

    fn highlight_hint<'h>(&self, hint: &'h str) -> Cow<'h, str> {
        Owned("\x1b[1m".to_owned() + hint + "\x1b[m")
    }

    fn highlight<'l>(&self, line: &'l str, pos: usize) -> Cow<'l, str> {
        self.highlighter.highlight(line, pos)
    }

    fn highlight_char(&self, line: &str, pos: usize, cursor: bool) -> bool {
        self.highlighter.highlight_char(line, pos, cursor)
    }
}

#[cfg(feature = "interactive")]
impl Validator for ForthHelper {
    fn validate(
        &self,
        ctx: &mut rustyline::validate::ValidationContext,
    ) -> RustyResult<rustyline::validate::ValidationResult> {
        self.validator.validate(ctx)
    }

    fn validate_while_typing(&self) -> bool {
        self.validator.validate_while_typing()
    }
}

#[cfg(feature = "interactive")]
impl rustyline::Helper for ForthHelper {}

#[cfg(feature = "interactive")]
impl InteractiveHAL {
    /// Create new interactive HAL
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Configure rustyline
        let config = Config::builder()
            .history_ignore_space(true)
            .completion_type(CompletionType::List)
            .edit_mode(EditMode::Emacs)
            .build();

        let helper = ForthHelper::new();
        let mut editor = Editor::with_config(config)?;
        editor.set_helper(Some(helper));

        // Set up history file
        let mut history_file = PathBuf::new();
        if let Some(home) = std::env::var_os("HOME") {
            history_file.push(home);
            history_file.push(".rforth_history");
        } else {
            history_file.push(".rforth_history");
        }

        Ok(Self {
            editor,
            history_file,
            native_hal: crate::hal::native::NativeHAL::new(),
            completion_words: Vec::new(),
        })
    }
}

#[cfg(feature = "interactive")]
impl PlatformHAL for InteractiveHAL {
    fn platform_name(&self) -> &'static str {
        "Native Interactive (x86_64)"
    }

    fn clock_frequency(&self) -> u32 {
        self.native_hal.clock_frequency()
    }

    fn available_memory(&self) -> usize {
        self.native_hal.available_memory()
    }

    fn core_count(&self) -> usize {
        self.native_hal.core_count()
    }

    fn init(&mut self) -> ForthResult {
        self.native_hal.init()
    }

    fn print(&self, text: &str) {
        self.native_hal.print(text)
    }

    fn read_line(&self) -> Option<String<256>> {
        // For compatibility, this method still uses basic stdin
        self.native_hal.read_line()
    }
}

#[cfg(feature = "interactive")]
impl crate::hal::InteractiveHAL for InteractiveHAL {
    fn read_line_interactive(&mut self, prompt: &str) -> Result<Option<std::string::String>, Box<dyn std::error::Error>> {
        match self.editor.readline(prompt) {
            Ok(line) => {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    self.add_history(trimmed);
                }
                Ok(Some(trimmed.to_string()))
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                // Ctrl-C
                Ok(None)
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                // Ctrl-D
                Ok(None)
            }
            Err(err) => Err(Box::new(err)),
        }
    }

    fn add_history(&mut self, line: &str) {
        let _ = self.editor.add_history_entry(line);
    }

    fn load_history(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        match self.editor.load_history(&self.history_file) {
            Ok(_) => Ok(()),
            Err(rustyline::error::ReadlineError::Io(ref err)) 
                if err.kind() == std::io::ErrorKind::NotFound => {
                // History file doesn't exist yet, that's fine
                Ok(())
            }
            Err(err) => Err(Box::new(err)),
        }
    }

    fn save_history(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.editor.save_history(&self.history_file)?;
        Ok(())
    }

    fn update_completion_words(&mut self, words: Vec<std::string::String>) {
        self.completion_words = words.clone();
        if let Some(ref mut helper) = self.editor.helper_mut() {
            helper.update_cached_words(words);
        }
    }
}

#[cfg(feature = "interactive")]
impl Default for InteractiveHAL {
    fn default() -> Self {
        Self::new().expect("Failed to create interactive HAL")
    }
}