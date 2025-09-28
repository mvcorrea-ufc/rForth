# Forth Words Reference - rForth Implementation

This document provides comprehensive documentation for all Forth words implemented in rForth, following the **Forth 2012 Standard** specification.

## Notation

- `( before -- after )` - Stack effect notation
- `n` - signed number (32-bit integer)
- `u` - unsigned number  
- `flag` - boolean flag (-1 for true, 0 for false)
- `addr` - memory address
- `c` - character (ASCII code)
- `xt` - execution token

## Implementation Status

- ✅ **Implemented and tested**
- ⚠️ **Partially implemented** 
- ❌ **Not implemented**
- 🔧 **Needs compilation fix**

---

## Stack Manipulation Words

### DUP ✅
**Stack Effect:** `( n -- n n )`  
**Description:** Duplicate the top stack item.

```forth
42 DUP      \ Result: 42 42 on stack
.           \ Prints: 42
.           \ Prints: 42
```

### DROP ✅  
**Stack Effect:** `( n -- )`  
**Description:** Remove the top stack item.

```forth
10 20 30    \ Stack: 10 20 30
DROP        \ Stack: 10 20
```

### SWAP ✅
**Stack Effect:** `( n1 n2 -- n2 n1 )`  
**Description:** Exchange the top two stack items.

```forth
10 20       \ Stack: 10 20
SWAP        \ Stack: 20 10
```

### OVER ✅
**Stack Effect:** `( n1 n2 -- n1 n2 n1 )`  
**Description:** Copy the second stack item to the top.

```forth
10 20       \ Stack: 10 20
OVER        \ Stack: 10 20 10
```

### ROT ✅
**Stack Effect:** `( n1 n2 n3 -- n2 n3 n1 )`  
**Description:** Rotate the top three stack items.

```forth
1 2 3       \ Stack: 1 2 3
ROT         \ Stack: 2 3 1
```

### DEPTH ✅
**Stack Effect:** `( -- n )`  
**Description:** Return the number of items on the data stack.

```forth
10 20 30    \ Stack: 10 20 30
DEPTH       \ Stack: 10 20 30 3
.           \ Prints: 3
```

### CLEAR ✅
**Stack Effect:** `( ... -- )`  
**Description:** Remove all items from the data stack.

```forth
1 2 3 4 5   \ Stack: 1 2 3 4 5
CLEAR       \ Stack: (empty)
```

---

## Arithmetic Words

### + ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Add n1 and n2.

```forth
5 3 +       \ Result: 8
15 -7 +     \ Result: 8
```

### - ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Subtract n2 from n1.

```forth
10 3 -      \ Result: 7
5 8 -       \ Result: -3
```

### * ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Multiply n1 by n2.

```forth
6 7 *       \ Result: 42
-3 4 *      \ Result: -12
```

### / ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Divide n1 by n2 (integer division).

```forth
15 3 /      \ Result: 5
17 3 /      \ Result: 5 (truncated)
-10 3 /     \ Result: -3
```

### MOD ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Return the remainder of n1 divided by n2.

```forth
17 5 MOD    \ Result: 2
-17 5 MOD   \ Result: -2
```

### /MOD ✅
**Stack Effect:** `( n1 n2 -- n3 n4 )`  
**Description:** Divide n1 by n2, giving quotient n4 and remainder n3.

```forth
17 5 /MOD   \ Result: 2 3 (remainder, quotient)
-17 5 /MOD  \ Result: -2 -3 (Forth division semantics)
```

### NEGATE ✅
**Stack Effect:** `( n -- -n )`  
**Description:** Negate the top stack item.

```forth
42 NEGATE   \ Result: -42
-17 NEGATE  \ Result: 17
```

### ABS ✅
**Stack Effect:** `( n -- |n| )`  
**Description:** Return the absolute value.

```forth
-42 ABS     \ Result: 42
17 ABS      \ Result: 17
```

### MIN ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Return the smaller of n1 and n2.

```forth
5 3 MIN     \ Result: 3
-2 7 MIN    \ Result: -2
```

### MAX ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Return the larger of n1 and n2.

```forth
5 3 MAX     \ Result: 5
-2 7 MAX    \ Result: 7
```

### 1+ ✅
**Stack Effect:** `( n -- n+1 )`  
**Description:** Add 1 to the top stack item.

```forth
41 1+       \ Result: 42
-1 1+       \ Result: 0
```

### 1- ✅
**Stack Effect:** `( n -- n-1 )`  
**Description:** Subtract 1 from the top stack item.

```forth
43 1-       \ Result: 42
1 1-        \ Result: 0
```

### 2* ✅
**Stack Effect:** `( n -- n*2 )`  
**Description:** Multiply by 2 (left shift).

```forth
21 2*       \ Result: 42
-5 2*       \ Result: -10
```

### 2/ ✅
**Stack Effect:** `( n -- n/2 )`  
**Description:** Divide by 2 (arithmetic right shift).

```forth
84 2/       \ Result: 42
-10 2/      \ Result: -5
```

---

## Logical and Bitwise Words

### AND ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Bitwise AND of n1 and n2.

```forth
12 10 AND   \ 1100 & 1010 = 1000 = 8
```

### OR ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Bitwise OR of n1 and n2.

```forth
12 10 OR    \ 1100 | 1010 = 1110 = 14
```

### XOR ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Bitwise XOR of n1 and n2.

```forth
12 10 XOR   \ 1100 ^ 1010 = 0110 = 6
```

### INVERT ✅
**Stack Effect:** `( n -- ~n )`  
**Description:** Bitwise NOT of n.

```forth
5 INVERT    \ ~5 = -6 (two's complement)
```

### LSHIFT ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Left shift n1 by n2 bits.

```forth
5 2 LSHIFT  \ 5 << 2 = 20
```

### RSHIFT ✅
**Stack Effect:** `( n1 n2 -- n3 )`  
**Description:** Right shift n1 by n2 bits.

```forth
20 2 RSHIFT \ 20 >> 2 = 5
```

---

## Comparison Words

### = ✅
**Stack Effect:** `( n1 n2 -- flag )`  
**Description:** Test if n1 equals n2.

```forth
5 5 =       \ Result: -1 (true)
3 7 =       \ Result: 0 (false)
```

### <> ✅
**Stack Effect:** `( n1 n2 -- flag )`  
**Description:** Test if n1 does not equal n2.

```forth
5 3 <>      \ Result: -1 (true)
7 7 <>      \ Result: 0 (false)
```

### < ✅
**Stack Effect:** `( n1 n2 -- flag )`  
**Description:** Test if n1 is less than n2.

```forth
3 7 <       \ Result: -1 (true)
7 3 <       \ Result: 0 (false)
```

### > ✅
**Stack Effect:** `( n1 n2 -- flag )`  
**Description:** Test if n1 is greater than n2.

```forth
7 3 >       \ Result: -1 (true)
3 7 >       \ Result: 0 (false)
```

### <= ✅
**Stack Effect:** `( n1 n2 -- flag )`  
**Description:** Test if n1 is less than or equal to n2.

```forth
3 7 <=      \ Result: -1 (true)
7 7 <=      \ Result: -1 (true)
7 3 <=      \ Result: 0 (false)
```

### >= ✅
**Stack Effect:** `( n1 n2 -- flag )`  
**Description:** Test if n1 is greater than or equal to n2.

```forth
7 3 >=      \ Result: -1 (true)
7 7 >=      \ Result: -1 (true)
3 7 >=      \ Result: 0 (false)
```

### 0= ✅
**Stack Effect:** `( n -- flag )`  
**Description:** Test if n equals zero.

```forth
0 0=        \ Result: -1 (true)
42 0=       \ Result: 0 (false)
```

### 0<> ✅
**Stack Effect:** `( n -- flag )`  
**Description:** Test if n does not equal zero.

```forth
42 0<>      \ Result: -1 (true)
0 0<>       \ Result: 0 (false)
```

### 0< ✅
**Stack Effect:** `( n -- flag )`  
**Description:** Test if n is negative.

```forth
-5 0<       \ Result: -1 (true)
42 0<       \ Result: 0 (false)
```

### 0> ✅
**Stack Effect:** `( n -- flag )`  
**Description:** Test if n is positive.

```forth
42 0>       \ Result: -1 (true)
-5 0>       \ Result: 0 (false)
0 0>        \ Result: 0 (false)
```

---

## Control Structure Words

### IF ✅
**Stack Effect:** `( flag -- )`  
**Description:** Begin conditional execution. Execute following code if flag is true (non-zero).

```forth
5 3 > IF ." Greater" THEN     \ Prints: Greater
2 8 > IF ." Greater" THEN     \ Prints nothing
```

### ELSE ✅
**Stack Effect:** `( -- )`  
**Description:** Alternate execution path for IF.

```forth
5 3 > IF ." Greater" ELSE ." Not greater" THEN     \ Prints: Greater
2 8 > IF ." Greater" ELSE ." Not greater" THEN     \ Prints: Not greater
```

### THEN ✅
**Stack Effect:** `( -- )`  
**Description:** End conditional execution block.

```forth
\ See IF and ELSE examples above
```

### DO ✅
**Stack Effect:** `( limit start -- )`  
**Description:** Begin definite loop from start to limit-1.

```forth
5 0 DO I . LOOP     \ Prints: 0 1 2 3 4
```

### LOOP ✅
**Stack Effect:** `( -- )`  
**Description:** End DO loop, increment index by 1.

```forth
\ See DO example above
```

### +LOOP ✅
**Stack Effect:** `( increment -- )`  
**Description:** End DO loop, increment index by increment.

```forth
10 0 DO I . 2 +LOOP     \ Prints: 0 2 4 6 8
```

### I ✅
**Stack Effect:** `( -- n )`  
**Description:** Current loop index (innermost loop).

```forth
3 0 DO I DUP * . LOOP   \ Prints: 0 1 4 (squares)
```

### J ✅
**Stack Effect:** `( -- n )`  
**Description:** Outer loop index (second innermost loop).

```forth
3 0 DO 
  2 0 DO I J + . LOOP 
LOOP                    \ Prints: 0 1 1 2 2 3
```

### K ✅
**Stack Effect:** `( -- n )`  
**Description:** Third-level loop index (third innermost loop).

```forth
2 0 DO 
  2 0 DO 
    2 0 DO I J K + + . LOOP 
  LOOP 
LOOP                    \ Prints: 0 1 1 2 1 2 2 3
```

### L ✅
**Stack Effect:** `( -- n )`  
**Description:** Fourth-level loop index (fourth innermost loop).

```forth
2 0 DO 
  2 0 DO 
    2 0 DO 
      2 0 DO I J K L + + + . LOOP 
    LOOP 
  LOOP 
LOOP                    \ Prints: 0 1 1 2 1 2 2 3 1 2 2 3 2 3 3 4
```

### LEAVE ✅
**Stack Effect:** `( -- )`  
**Description:** Exit current loop immediately.

```forth
10 0 DO 
  I . 
  I 5 = IF LEAVE THEN 
LOOP                    \ Prints: 0 1 2 3 4 5
```

### BEGIN ❌
**Stack Effect:** `( -- )`  
**Description:** Begin indefinite loop.

```forth
0 BEGIN DUP . 1+ DUP 5 = UNTIL DROP   \ Prints: 0 1 2 3 4
```

### UNTIL ❌
**Stack Effect:** `( flag -- )`  
**Description:** End BEGIN loop when flag is true.

```forth
\ See BEGIN example above
```

### WHILE ❌
**Stack Effect:** `( flag -- )`  
**Description:** Continue BEGIN loop while flag is true.

```forth
0 BEGIN DUP 5 < WHILE DUP . 1+ REPEAT DROP   \ Prints: 0 1 2 3 4
```

### REPEAT ❌
**Stack Effect:** `( -- )`  
**Description:** End BEGIN...WHILE loop.

```forth
\ See WHILE example above
```

---

## Input/Output Words

### . ✅
**Stack Effect:** `( n -- )`  
**Description:** Print top of stack as signed decimal number followed by space.

```forth
42 .        \ Prints: 42 
-17 .       \ Prints: -17 
```

### .R ✅
**Stack Effect:** `( n width -- )`  
**Description:** Print n right-justified in field of width.

```forth
42 5 .R     \ Prints: "   42 "
123 8 .R    \ Prints: "     123 "
7 2 .R      \ Prints: " 7 "
```

### U. ✅
**Stack Effect:** `( u -- )`  
**Description:** Print unsigned number.

```forth
42 U.       \ Prints: 42 
-1 U.       \ Prints: 4294967295 (on 32-bit system)
-100 U.     \ Prints: 4294967196
```

### EMIT ✅
**Stack Effect:** `( c -- )`  
**Description:** Print character with ASCII code c.

```forth
65 EMIT     \ Prints: A
72 101 108 108 111 EMIT EMIT EMIT EMIT EMIT   \ Prints: Hello
```

### CR ✅
**Stack Effect:** `( -- )`  
**Description:** Print carriage return (newline).

```forth
." Hello" CR ." World"     \ Prints: Hello
                          \         World
```

### SPACE ✅
**Stack Effect:** `( -- )`  
**Description:** Print one space character.

```forth
." Hello" SPACE ." World"  \ Prints: Hello World
```

### SPACES ✅
**Stack Effect:** `( n -- )`  
**Description:** Print n space characters.

```forth
5 SPACES ." Hello"         \ Prints: "     Hello"
```

### ." ⚠️
**Stack Effect:** `( -- )`  
**Description:** Print string literal until closing quote.

```forth
." Hello, World!"          \ Prints: Hello, World!
```
*Note: Currently prints placeholder text. Needs proper string parsing.*

### TYPE ❌
**Stack Effect:** `( addr u -- )`  
**Description:** Print u characters starting at addr.

```forth
S" Hello" TYPE             \ Prints: Hello
```

### KEY ❌
**Stack Effect:** `( -- c )`  
**Description:** Read one character from input.

```forth
KEY DUP EMIT               \ Echo typed character
```

### WORD ❌
**Stack Effect:** `( char -- addr )`  
**Description:** Parse next word from input delimited by char.

```forth
BL WORD COUNT TYPE         \ Parse and print next word
```

---

## Memory Access Words

### @ ❌
**Stack Effect:** `( addr -- n )`  
**Description:** Fetch 32-bit value from memory address.

```forth
VARIABLE X
42 X !
X @                        \ Result: 42
```

### ! ❌
**Stack Effect:** `( n addr -- )`  
**Description:** Store 32-bit value n at memory address.

```forth
VARIABLE X
42 X !                     \ Store 42 in X
```

### +! ❌
**Stack Effect:** `( n addr -- )`  
**Description:** Add n to the value at memory address.

```forth
VARIABLE X
10 X !
5 X +!
X @                        \ Result: 15
```

### C@ ❌
**Stack Effect:** `( addr -- c )`  
**Description:** Fetch 8-bit character from memory address.

```forth
CREATE BUFFER 10 ALLOT
65 BUFFER C!
BUFFER C@                  \ Result: 65
```

### C! ❌
**Stack Effect:** `( c addr -- )`  
**Description:** Store 8-bit character at memory address.

```forth
\ See C@ example above
```

---

## Dictionary Words

### WORDS ✅
**Stack Effect:** `( -- )`  
**Description:** List all words in the dictionary.

```forth
WORDS                      \ Prints all available words
```

### FIND ❌
**Stack Effect:** `( addr -- addr 0 | xt 1 | xt -1 )`  
**Description:** Find word in dictionary.

```forth
S" DUP" FIND               \ Find DUP word
```

### ' ❌
**Stack Effect:** `( -- xt )`  
**Description:** Get execution token of next word.

```forth
' DUP                      \ Get execution token for DUP
```

### EXECUTE ❌
**Stack Effect:** `( xt -- )`  
**Description:** Execute word with execution token xt.

```forth
' DUP EXECUTE              \ Same as just typing DUP
```

---

## Definition Words

### : ✅
**Stack Effect:** `( -- )`  
**Description:** Begin compilation of new word definition.

```forth
: SQUARE DUP * ;           \ Define SQUARE word
5 SQUARE .                 \ Prints: 25

: DOUBLE 2 * ;             \ Define DOUBLE word
: QUADRUPLE DOUBLE DOUBLE ; \ Word calling other words
3 QUADRUPLE .              \ Prints: 12
```

### ; ✅
**Stack Effect:** `( -- )`  
**Description:** End compilation of word definition.

```forth
\ See : example above
\ ; is immediate and terminates word compilation
```

### CONSTANT ❌
**Stack Effect:** `( n -- )`  
**Description:** Define a constant.

```forth
42 CONSTANT ANSWER
ANSWER .                   \ Prints: 42
```

### VARIABLE ❌
**Stack Effect:** `( -- )`  
**Description:** Define a variable.

```forth
VARIABLE COUNT
10 COUNT !
COUNT @ .                  \ Prints: 10
```

### CREATE ❌
**Stack Effect:** `( -- )`  
**Description:** Create new dictionary entry.

```forth
CREATE BUFFER 100 ALLOT    \ Create 100-byte buffer
```

### ALLOT ❌
**Stack Effect:** `( n -- )`  
**Description:** Allocate n bytes of memory.

```forth
\ See CREATE example above
```

---

## File I/O Words

### SAVE-WORDS ✅
**Stack Effect:** `( -- )`  
**Description:** Save all user-defined words to a file named 'words.forth'.

```forth
: DOUBLE 2 * ;
: TRIPLE 3 * ;
SAVE-WORDS                 \ Saves DOUBLE and TRIPLE to words.forth
```

### LOAD-WORDS ✅
**Stack Effect:** `( -- )`  
**Description:** Load word definitions from 'words.forth' file.

```forth
LOAD-WORDS                 \ Restores all saved word definitions
5 DOUBLE .                 \ Prints: 10 (if DOUBLE was saved)
```

### EXPORT-WORDS ✅
**Stack Effect:** `( -- )`  
**Description:** Export all user-defined words to 'exported_words.forth' file with enhanced formatting.

```forth
: DOUBLE 2 * ;
: QUADRUPLE DOUBLE DOUBLE ;
EXPORT-WORDS               \ Exports DOUBLE and QUADRUPLE to exported_words.forth
```

### IMPORT-WORDS ✅
**Stack Effect:** `( -- )`  
**Description:** Import word definitions from 'exported_words.forth' file.

```forth
IMPORT-WORDS               \ Restores all exported word definitions
3 QUADRUPLE .              \ Prints: 12 (if QUADRUPLE was exported)
```

---

## System Words

### BYE ✅
**Stack Effect:** `( -- )`  
**Description:** Exit the Forth system.

```forth
BYE                        \ Exits rForth
```

### RESET ❌
**Stack Effect:** `( -- )`  
**Description:** Reset the Forth system to initial state.

```forth
RESET                      \ Clears stacks and resets VM
```

### ABORT ❌
**Stack Effect:** `( -- )`  
**Description:** Clear stacks and return to command prompt.

```forth
: TEST 1 2 3 ABORT 4 5 ;
TEST                       \ Only executes 1 2 3, then aborts
```

### QUIT ❌
**Stack Effect:** `( -- )`  
**Description:** Clear return stack and return to command prompt.

```forth
QUIT                       \ Return to main loop
```

---

## Compilation Examples

### Simple Word Definition
```forth
: GREET ." Hello, " ." World!" CR ;
GREET                      \ Prints: Hello, World!
```

### Conditional Word
```forth
: SIGN DUP 0< IF ." negative " ELSE DUP 0> IF ." positive " ELSE ." zero " THEN THEN DROP ;
5 SIGN                     \ Prints: positive
-3 SIGN                    \ Prints: negative
0 SIGN                     \ Prints: zero
```

### Loop Example
```forth
: COUNTDOWN DUP 1+ 1 DO I . -1 +LOOP ." Blast off!" CR ;
5 COUNTDOWN                \ Prints: 5 4 3 2 1 Blast off!
```

### Nested Loops
```forth
: MULTIPLICATION-TABLE
  11 1 DO 
    11 1 DO 
      I J * 3 .R SPACE 
    LOOP 
    CR 
  LOOP ;
MULTIPLICATION-TABLE       \ Prints multiplication table
```

---

## Implementation Notes

### Current Status
- **Core stack operations**: Fully implemented ✅
- **Enhanced arithmetic**: Fully implemented ✅ (including 1+, 1-, 2*, 2/, /MOD)
- **Control structures**: IF/THEN/ELSE, DO/LOOP implemented ✅
- **Loop indices**: I, J, K, L fully implemented ✅ (up to 4-level nesting)
- **Comparison operations**: Fully implemented ✅
- **Basic I/O**: Partially implemented ⚠️ (., CR, EMIT working; ." needs improvement)
- **Enhanced I/O**: .R, U., ? implemented ✅
- **Word definitions**: Fully implemented ✅ (: ; syntax, recursive calls)
- **File I/O**: Fully implemented ✅ (SAVE-WORDS, LOAD-WORDS, EXPORT-WORDS, IMPORT-WORDS)
- **Memory operations**: Not implemented ❌

### Compilation Architecture
rForth uses a **compilation-based approach** for control structures:

1. **Parse Phase**: Convert source to tokens
2. **Compile Phase**: Generate instruction sequences with branch address back-patching
3. **Execute Phase**: Run compiled instructions with proper IP management

This approach ensures robust handling of nested control structures and follows patterns used in proven C implementations like libforth and cforth.

### Recursive Word Definitions
rForth supports **recursive word definitions** using a DeferredCall system:

```forth
\ Simple recursive example
: TEST-RECURSION DUP . DUP 1 - DUP TEST-RECURSION ;

\ Mathematical recursive example (factorial framework)
: FACTORIAL 
  DUP 1 <= IF 
    DROP 1 
  ELSE 
    DUP 1 - FACTORIAL * 
  THEN ;
```

**Technical Implementation:**
- Unknown words during compilation are stored as `DeferredCall` instructions
- At execution time, DeferredCall instructions are resolved by dictionary lookup
- Enables forward references and recursive algorithms
- Complete save/load cycle preserves recursive relationships

### Word-to-Word Calls
Words can call other user-defined words seamlessly:

```forth
: DOUBLE 2 * ;
: QUADRUPLE DOUBLE DOUBLE ;    \ Calls DOUBLE twice
: OCTUPLE QUADRUPLE QUADRUPLE ; \ Calls QUADRUPLE twice

5 OCTUPLE .                    \ Prints: 40
```

### File Persistence
Complete word definition lifecycle with file I/O:

```forth
\ Define words
: SQUARE DUP * ;
: CUBE DUP SQUARE * ;

\ Save to file
SAVE-WORDS

\ Reset system, then restore
LOAD-WORDS

\ Test restored functionality
5 CUBE .                       \ Prints: 125
```

### Future Enhancements
- Complete Forth 2012 Standard word set
- String handling and parsing improvements (.\" TYPE S\")
- Memory management words (@, !, VARIABLE, CONSTANT)
- Enhanced I/O words (.R, U., ?)
- Floating-point support (optional)
- Network connectivity for word repositories

---

*This documentation follows the Forth 2012 Standard specification and documents the current implementation status in rForth.*

---
*FORTH_WORDS.md - Version 2.1.0 - Updated: 2025-01-15 - Added K,L loop indices and enhanced I/O words*