# rForth User Guide

**Version**: 1.2.0  
**Last Updated**: 2025-09-28  
**Scope**: User documentation, Forth words reference, and quick reference  

## Table of Contents

1. [Getting Started](#getting-started)
2. [Forth Words Reference](#forth-words-reference)
3. [Quick Reference Card](#quick-reference-card)
4. [Implementation Status](#implementation-status)
5. [Recursive Word Definitions](#recursive-word-definitions)
6. [File I/O Operations](#file-io-operations)

## Getting Started

### Installation

```bash
cargo build --release
cargo run
```

### Basic Usage

```forth
42 DUP +        \ Result: 84
5 3 -           \ Result: 2
: SQUARE DUP * ; \ Define a word
7 SQUARE        \ Result: 49
```

### Stack Notation

- `( before -- after )` - Stack effect notation
- `n` - signed 32-bit integer
- `addr` - memory address
- `u` - unsigned integer
- `flag` - boolean (0 = false, non-zero = true)

## Forth Words Reference

This section documents all implemented Forth words following the **Forth 2012 Standard**.

### Stack Operations

#### DUP ✅
**Stack Effect:** `( n -- n n )`  
**Description:** Duplicate the top stack item.
```forth
42 DUP          \ Stack: 42 42
```

#### DROP ✅
**Stack Effect:** `( n -- )`  
**Description:** Remove the top stack item.
```forth
42 17 DROP      \ Stack: 42
```

#### SWAP ✅
**Stack Effect:** `( n1 n2 -- n2 n1 )`  
**Description:** Exchange the top two stack items.
```forth
42 17 SWAP      \ Stack: 17 42
```

#### OVER ✅
**Stack Effect:** `( n1 n2 -- n1 n2 n1 )`  
**Description:** Copy the second stack item to the top.
```forth
42 17 OVER      \ Stack: 42 17 42
```

#### ROT ✅
**Stack Effect:** `( n1 n2 n3 -- n2 n3 n1 )`  
**Description:** Rotate the top three stack items.
```forth
1 2 3 ROT       \ Stack: 2 3 1
```

### Arithmetic Operations

#### + ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Add n1 and n2.
```forth
42 17 +         \ Result: 59
```

#### - ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Subtract n2 from n1.
```forth
42 17 -         \ Result: 25
```

#### * ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Multiply n1 and n2.
```forth
6 7 *           \ Result: 42
```

#### / ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Divide n1 by n2.
```forth
84 2 /          \ Result: 42
```

#### MOD ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Remainder of n1 divided by n2.
```forth
17 5 MOD        \ Result: 2
```

#### 1+ ✅
**Stack Effect:** `( n -- n+1 )`  
**Description:** Add 1 to n.
```forth
41 1+           \ Result: 42
```

#### 1- ✅
**Stack Effect:** `( n -- n-1 )`  
**Description:** Subtract 1 from n.
```forth
43 1-           \ Result: 42
```

#### 2* ✅
**Stack Effect:** `( n -- n*2 )`  
**Description:** Multiply n by 2.
```forth
21 2*           \ Result: 42
```

#### 2/ ✅
**Stack Effect:** `( n -- n/2 )`  
**Description:** Divide n by 2.
```forth
84 2/           \ Result: 42
```

#### /MOD ✅
**Stack Effect:** `( n1 n2 -- remainder quotient )`  
**Description:** Divide n1 by n2, returning remainder and quotient.
```forth
17 5 /MOD       \ Stack: 2 3 (remainder=2, quotient=3)
```

### Comparison Operations

#### = ✅
**Stack Effect:** `( n1 n2 -- flag )`  
**Description:** Test if n1 equals n2.
```forth
42 42 =         \ Result: -1 (true)
42 17 =         \ Result: 0 (false)
```

#### < ✅
**Stack Effect:** `( n1 n2 -- flag )`  
**Description:** Test if n1 is less than n2.
```forth
17 42 <         \ Result: -1 (true)
```

#### > ✅
**Stack Effect:** `( n1 n2 -- flag )`  
**Description:** Test if n1 is greater than n2.
```forth
42 17 >         \ Result: -1 (true)
```

### Logical Operations

#### AND ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Bitwise AND of n1 and n2.
```forth
15 7 AND        \ Result: 7
```

#### OR ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Bitwise OR of n1 and n2.
```forth
8 4 OR          \ Result: 12
```

#### XOR ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Bitwise XOR of n1 and n2.
```forth
15 7 XOR        \ Result: 8
```

#### INVERT ✅
**Stack Effect:** `( n1 -- n2 )`  
**Description:** Bitwise complement of n1.
```forth
0 INVERT        \ Result: -1
```

### Control Structures

#### IF...THEN ✅
**Description:** Conditional execution.
```forth
: TEST-IF ( n -- )
  DUP 0 > IF
    ." Positive"
  THEN ;
```

#### IF...ELSE...THEN ✅
**Description:** Conditional execution with alternative.
```forth
: TEST-IF-ELSE ( n -- )
  DUP 0 > IF
    ." Positive"
  ELSE
    ." Zero or negative"
  THEN ;
```

#### DO...LOOP ✅
**Description:** Counted loop.
```forth
: COUNT-UP ( limit start -- )
  DO
    I .           \ Print loop index
  LOOP ;

10 0 COUNT-UP     \ Prints: 0 1 2 3 4 5 6 7 8 9
```

#### DO...+LOOP ✅
**Description:** Counted loop with variable increment.
```forth
: COUNT-BY-TWOS ( limit start -- )
  DO
    I .
    2             \ Increment by 2
  +LOOP ;

10 0 COUNT-BY-TWOS  \ Prints: 0 2 4 6 8
```

### Word Definition

#### : (colon) ✅
**Description:** Start word definition.
```forth
: SQUARE ( n -- n^2 )
  DUP * ;
```

#### ; (semicolon) ✅
**Description:** End word definition.

### I/O Operations

#### . ✅
**Stack Effect:** `( n -- )`  
**Description:** Print number followed by space.
```forth
42 .            \ Output: "42 "
```

#### CR ✅
**Stack Effect:** `( -- )`  
**Description:** Print newline.
```forth
42 . CR         \ Output: "42 \n"
```

### File I/O Words

#### SAVE-WORDS ✅
**Stack Effect:** `( -- )`  
**Description:** Save all user-defined words to words.forth file.
```forth
: DOUBLE 2 * ;
: TRIPLE 3 * ;
SAVE-WORDS      \ Saves DOUBLE and TRIPLE to file
```

#### LOAD-WORDS ✅
**Stack Effect:** `( -- )`  
**Description:** Load words from words.forth file.
```forth
LOAD-WORDS      \ Loads previously saved words
```

### Loop Index Words

#### I ✅
**Stack Effect:** `( -- n )`  
**Description:** Current loop index (innermost loop).
```forth
5 0 DO I . LOOP \ Prints: 0 1 2 3 4
```

#### J ✅
**Stack Effect:** `( -- n )`  
**Description:** Outer loop index (second level).
```forth
3 0 DO
  3 0 DO
    I . J .
  LOOP
LOOP
```

#### K ✅
**Stack Effect:** `( -- n )`  
**Description:** Third-level loop index.

#### L ✅
**Stack Effect:** `( -- n )`  
**Description:** Fourth-level loop index.

## Recursive Word Definitions

### Overview

rForth supports recursive word definitions through a DeferredCall mechanism that resolves word names at execution time.

### Examples

#### Factorial
```forth
: FACTORIAL ( n -- n! )
  DUP 1 > IF
    DUP 1- FACTORIAL *
  THEN ;

5 FACTORIAL     \ Result: 120
```

#### Fibonacci
```forth
: FIB ( n -- fib(n) )
  DUP 2 < IF
    DROP 1
  ELSE
    DUP 1- FIB
    SWAP 2- FIB
    +
  THEN ;

8 FIB           \ Result: 34
```

### Implementation Details

- **Forward References**: Words can call themselves before definition is complete
- **Mutual Recursion**: Words can call each other recursively
- **Stack Safety**: Maximum recursion depth of 16 levels
- **Performance**: Efficient resolution through deferred call mechanism

## File I/O Operations

### Saving Words

The `SAVE-WORDS` primitive saves all user-defined words to a file:

```forth
: HELPER-WORD 2 * ;
: MAIN-WORD HELPER-WORD 1+ ;
SAVE-WORDS
```

Creates `words.forth` file:
```forth
: HELPER-WORD 2 * ;
: MAIN-WORD HELPER-WORD 1+ ;
```

### Loading Words

The `LOAD-WORDS` primitive loads words from the file:

```forth
LOAD-WORDS      \ Restores all saved words
```

### File Format

- Standard Forth source format
- One word definition per line
- Preserves word names and implementations
- Compatible with standard Forth systems

## Quick Reference Card

### Stack Operations
| Word | Stack Effect | Description |
|------|--------------|-------------|
| DUP  | `( n -- n n )` | Duplicate top |
| DROP | `( n -- )` | Remove top |
| SWAP | `( n1 n2 -- n2 n1 )` | Exchange top two |
| OVER | `( n1 n2 -- n1 n2 n1 )` | Copy second to top |
| ROT  | `( n1 n2 n3 -- n2 n3 n1 )` | Rotate top three |

### Arithmetic
| Word | Stack Effect | Description |
|------|--------------|-------------|
| +    | `( n1 n2 -- n3 )` | Add |
| -    | `( n1 n2 -- n3 )` | Subtract |
| *    | `( n1 n2 -- n3 )` | Multiply |
| /    | `( n1 n2 -- n3 )` | Divide |
| MOD  | `( n1 n2 -- n3 )` | Modulo |
| 1+   | `( n -- n+1 )` | Increment |
| 1-   | `( n -- n-1 )` | Decrement |
| 2*   | `( n -- n*2 )` | Double |
| 2/   | `( n -- n/2 )` | Halve |
| /MOD | `( n1 n2 -- rem quot )` | Divide with remainder |

### Comparison
| Word | Stack Effect | Description |
|------|--------------|-------------|
| =    | `( n1 n2 -- flag )` | Equal |
| <    | `( n1 n2 -- flag )` | Less than |
| >    | `( n1 n2 -- flag )` | Greater than |

### Control Structures
| Structure | Description | Example |
|-----------|-------------|----------|
| `IF...THEN` | Conditional | `n 0 > IF ." positive" THEN` |
| `IF...ELSE...THEN` | Alternative | `n 0 > IF ." pos" ELSE ." neg" THEN` |
| `DO...LOOP` | Counted loop | `10 0 DO I . LOOP` |
| `DO...+LOOP` | Variable increment | `10 0 DO I . 2 +LOOP` |

### Word Definition
| Word | Description | Example |
|------|-------------|----------|
| `:` | Start definition | `: SQUARE DUP * ;` |
| `;` | End definition | |

## Implementation Status

### ✅ Completed Features

- **Core Stack Operations**: DUP, DROP, SWAP, OVER, ROT
- **Arithmetic**: +, -, *, /, MOD, 1+, 1-, 2*, 2/, /MOD
- **Comparison**: =, <, >
- **Logical**: AND, OR, XOR, INVERT
- **Control Structures**: IF/THEN/ELSE, DO/LOOP/+LOOP
- **Word Definition**: Colon definitions with recursion support
- **I/O**: . (print), CR (newline)
- **File I/O**: SAVE-WORDS, LOAD-WORDS
- **Loop Indices**: I, J, K, L
- **Recursive Definitions**: Full support with stack safety

### 🚧 In Progress

- **String Handling**: S", TYPE, ."
- **Enhanced I/O**: .R, U., ?
- **Memory Operations**: @, !, +!, C@, C!

### 📋 Planned

- **Additional Control**: BEGIN/UNTIL/WHILE/REPEAT
- **Case Statements**: CASE/OF/ENDOF/ENDCASE
- **Variables**: VARIABLE, CONSTANT
- **Arrays**: CREATE, ALLOT, ,

## Change Log

### Version 1.2.0 (2025-09-28)
- Consolidated user documentation
- Added comprehensive word reference
- Documented recursive word capabilities
- Added file I/O documentation
- Updated implementation status

### Version 1.1.0 (2025-09-28)
- Added recursive word definition examples
- Documented stack safety features
- Added loop index words (I, J, K, L)
- Enhanced control structure documentation

### Version 1.0.0 (2025-09-28)
- Initial user guide
- Core word reference
- Basic examples and usage patterns

---

*USER_GUIDE.md - Version 1.2.0 - Updated: 2025-09-28 - Consolidated user documentation, Forth words reference, and quick reference*
