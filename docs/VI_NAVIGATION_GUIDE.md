# rForth Vi Navigation Guide

rForth now uses Vi key bindings by default in the interactive REPL, providing powerful word-level navigation and token editing capabilities.

## Vi Mode Overview

The REPL operates in two modes:

### Insert Mode (Default)
- **Purpose**: For entering text normally
- **Indicator**: You can type characters directly
- **Switch to Normal Mode**: Press `Esc`

### Normal Mode  
- **Purpose**: For navigation and editing commands
- **Indicator**: Cursor changes (implementation dependent)
- **Switch to Insert Mode**: Use `i`, `a`, `I`, or `A` commands

## Word-Level Navigation (Normal Mode)

### Moving Between Tokens/Words
- `w` - Move forward to next word start
- `b` - Move backward to previous word start  
- `e` - Move to end of current word
- `W` - Move forward to next WORD (space-delimited)
- `B` - Move backward to previous WORD (space-delimited)
- `E` - Move to end of current WORD

### Line Navigation
- `0` - Move to beginning of line
- `$` - Move to end of line
- `^` - Move to first non-whitespace character

### Character Navigation
- `h` - Move left one character
- `l` - Move right one character
- `j` - Move down (in multi-line contexts)
- `k` - Move up (in multi-line contexts)

## Token Editing (Normal Mode)

### Deleting Tokens/Words
- `x` - Delete character under cursor
- `dw` - Delete from cursor to start of next word
- `db` - Delete from cursor to start of previous word
- `dd` - Delete entire line
- `D` - Delete from cursor to end of line

### Changing Tokens/Words
- `cw` - Change word (delete word and enter insert mode)
- `cb` - Change backward word
- `cc` - Change entire line
- `C` - Change from cursor to end of line

### Entering Insert Mode
- `i` - Insert at cursor position
- `I` - Insert at beginning of line
- `a` - Append after cursor
- `A` - Append at end of line
- `o` - Open new line below and insert
- `O` - Open new line above and insert

## Tab Completion

Tab completion works in both modes:
- **Tab** - Show/cycle through completions
- **Shift+Tab** - Cycle backward through completions

## Practical Examples

### Example 1: Editing a Forth Expression
```
Initial: 10 DUP 5 + .
```

1. Type the expression in Insert Mode
2. Press `Esc` to enter Normal Mode
3. Press `w` twice to move to "5"
4. Press `cw` to change the word
5. Type "3" and press `Esc`
6. Result: `10 DUP 3 + .`

### Example 2: Quick Word Deletion
```
Initial: 42 UNNECESSARY_WORD DROP .
```

1. Press `Esc` to enter Normal Mode
2. Navigate to "UNNECESSARY_WORD" with `w`
3. Press `dw` to delete the word
4. Result: `42 DROP .`

### Example 3: Token-by-Token Navigation
```
Expression: : SQUARE DUP * ;
```

1. Press `Esc` for Normal Mode
2. Press `w` repeatedly to move through: `:` → `SQUARE` → `DUP` → `*` → `;`
3. Press `b` to move backward through tokens
4. Use `cw` on any token to change it

## History Navigation

- **Up Arrow** / **Ctrl+P** - Previous command
- **Down Arrow** / **Ctrl+N** - Next command

## Advanced Tips

1. **Combining Commands**: `2w` moves forward 2 words, `3dw` deletes 3 words
2. **Dot Repetition**: `.` repeats the last change command
3. **Word vs WORD**: `w` stops at punctuation, `W` only stops at spaces
4. **Quick Line Editing**: `cc` to change entire line, `dd` to delete entire line

## Common Workflow

1. Enter Forth expression in Insert Mode
2. Press `Esc` to switch to Normal Mode
3. Use `w`/`b` to navigate between tokens
4. Use `cw` to change specific words/numbers
5. Use `i` or `a` to return to Insert Mode when needed
6. Press `Enter` to execute the Forth code

This Vi navigation system makes it very efficient to edit complex Forth expressions by treating each word/number as a separate token that can be individually selected and modified.