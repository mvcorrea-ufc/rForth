\ =============================================================================
\ Word Definitions and Functions - Intermediate Level
\ =============================================================================
\ Learn to create your own words (functions) in Forth. Master the art of
\ building reusable code, understanding compilation, and creating modular
\ programs that grow from simple building blocks.
\
\ HOW TO RUN: cargo run -- examples/intermediate/02_word_definitions.forth
\ ALSO USED AS: System test for word definition and execution robustness
\ =============================================================================

.\" Word Definitions and Functions!\" CR CR

\ =============================================================================
\ LESSON 1: Your First Word Definition
\ =============================================================================
.\" LESSON 1: Creating Your First Word\" CR
.\" ----------------------------------\" CR

.\" Words are defined using : name ... ; syntax\" CR
.\" Think of them as custom functions you create\" CR CR

\ Define a simple word
: HELLO .\" Hello, World!\" CR ;

.\" Testing our first word:\" CR
HELLO

\ Define a word that doubles a number
: DOUBLE 2 * ;

.\" Testing DOUBLE:\" CR
5 DOUBLE . .\" 5 doubled = 10\" CR
7 DOUBLE . .\" 7 doubled = 14\" CR CR

\ Define a word that calculates square
: SQUARE DUP * ;

.\" Testing SQUARE:\" CR
4 SQUARE . .\" 4 squared = 16\" CR
9 SQUARE . .\" 9 squared = 81\" CR CR

.\" ✅ First word definitions created!\" CR CR

\ =============================================================================
\ LESSON 2: Words with Multiple Operations
\ =============================================================================
.\" LESSON 2: Multi-Operation Words\" CR
.\" -------------------------------\" CR

.\" Words can perform multiple operations in sequence\" CR CR

\ Calculate area of a circle (approximation)
: CIRCLE-AREA 
  DUP *        \ square the radius
  314159 *     \ multiply by pi (approximated)
  100000 /     \ scale back down
;

.\" Testing CIRCLE-AREA:\" CR
5 CIRCLE-AREA . .\" Circle area (r=5) ≈ 78\" CR
10 CIRCLE-AREA . .\" Circle area (r=10) ≈ 314\" CR CR

\ Convert Fahrenheit to Celsius
: F-TO-C 
  32 -         \ subtract 32
  5 *          \ multiply by 5
  9 /          \ divide by 9
;

.\" Testing temperature conversion:\" CR
212 F-TO-C . .\" 212°F = 100°C\" CR
32 F-TO-C . .\" 32°F = 0°C\" CR
98 F-TO-C . .\" 98°F ≈ 36°C\" CR CR

\ Calculate compound interest (simplified)
: COMPOUND-INTEREST 
  OVER OVER    \ duplicate principal and rate
  100 + *      \ principal * (100 + rate)
  100 /        \ divide by 100
;

.\" Testing compound interest:\" CR
1000 5 COMPOUND-INTEREST . .\" $1000 at 5% = $1050\" CR CR

.\" ✅ Multi-operation words mastered!\" CR CR

\ =============================================================================
\ LESSON 3: Words Calling Other Words
\ =============================================================================
.\" LESSON 3: Word Composition\" CR
.\" --------------------------\" CR

.\" Words can call other words to build complexity\" CR CR

\ Build up from simple operations
: TRIPLE 3 * ;
: QUADRUPLE DOUBLE DOUBLE ;
: SEXTUPLE TRIPLE DOUBLE ;

.\" Testing word composition:\" CR
5 TRIPLE . .\" 5 tripled = 15\" CR
3 QUADRUPLE . .\" 3 quadrupled = 12\" CR
2 SEXTUPLE . .\" 2 sextupled = 12\" CR CR

\ Geometry words building on each other
: CUBE DUP SQUARE * ;
: SPHERE-VOLUME 
  CUBE           \ radius cubed
  4 *            \ multiply by 4
  314159 *       \ multiply by pi
  300000 /       \ divide by 3 and scale
;

.\" Testing geometry composition:\" CR
3 CUBE . .\" 3 cubed = 27\" CR
3 SPHERE-VOLUME . .\" Sphere volume (r=3) ≈ 113\" CR CR

\ Financial calculations
: DISCOUNT 
  100 SWAP -     \ 100 - discount_percent
  * 100 /        \ calculate discounted price
;

: TAX-INCLUDED 
  DUP 8 *        \ calculate 8% tax
  100 / +        \ add tax to price
;

: FINAL-PRICE 
  20 DISCOUNT    \ apply 20% discount
  TAX-INCLUDED   \ then add tax
;

.\" Testing financial composition:\" CR
100 20 DISCOUNT . .\" $100 with 20% discount = $80\" CR
100 TAX-INCLUDED . .\" $100 with 8% tax = $108\" CR
100 FINAL-PRICE . .\" $100 discounted then taxed = $86\" CR CR

.\" ✅ Word composition mastered!\" CR CR

\ =============================================================================
\ LESSON 4: Conditional Words
\ =============================================================================
.\" LESSON 4: Words with Conditions\" CR
.\" -------------------------------\" CR

.\" Words can include IF/THEN/ELSE logic\" CR CR

\ Check if a number is even
: IS-EVEN 
  2 MOD 0= 
;

\ Absolute value function
: ABS 
  DUP 0< IF 
    NEGATE 
  THEN 
;

\ Maximum of two numbers (alternative to MAX)
: MY-MAX 
  2DUP < IF 
    SWAP 
  THEN 
  DROP 
;

\ Sign of a number (-1, 0, or 1)
: SIGN 
  DUP 0< IF 
    DROP -1 
  ELSE 
    0> IF 
      1 
    ELSE 
      0 
    THEN 
  THEN 
;

.\" Testing conditional words:\" CR
8 IS-EVEN . .\" 8 is even (true = -1)\" CR
7 IS-EVEN . .\" 7 is even (false = 0)\" CR
-42 ABS . .\" |-42| = 42\" CR
5 12 MY-MAX . .\" max(5,12) = 12\" CR
-5 SIGN . .\" sign(-5) = -1\" CR
0 SIGN . .\" sign(0) = 0\" CR
7 SIGN . .\" sign(7) = 1\" CR CR

.\" ✅ Conditional words mastered!\" CR CR

\ =============================================================================
\ LESSON 5: Words with Loops
\ =============================================================================
.\" LESSON 5: Words with Loops\" CR
.\" --------------------------\" CR

.\" Words can contain loops for repetitive operations\" CR CR

\ Calculate factorial
: FACTORIAL 
  DUP 1 <= IF 
    DROP 1 
  ELSE 
    1 SWAP 1 + 1 DO 
      I * 
    LOOP 
  THEN 
;

\ Sum from 1 to n
: SUM-TO-N 
  DUP 1 <= IF 
    DROP 0 
  ELSE 
    DUP 1 + 1 DO 
      I + 
    LOOP 
    SWAP DROP 
  THEN 
;

\ Print a character n times
: PRINT-CHAR 
  0 DO 
    DUP EMIT 
  LOOP 
  DROP 
;

\ Count digits in a number
: COUNT-DIGITS 
  ABS 
  DUP 0= IF 
    DROP 1 
  ELSE 
    0 SWAP 
    BEGIN 
      DUP 0> 
    WHILE 
      10 / 
      SWAP 1 + SWAP 
    REPEAT 
    DROP 
  THEN 
;

.\" Testing words with loops:\" CR
5 FACTORIAL . .\" 5! = 120\" CR
10 SUM-TO-N . .\" Sum 1-10 = 55\" CR
42 5 PRINT-CHAR .\" (prints 5 asterisks: ***** )\" CR
123 COUNT-DIGITS . .\" 123 has 3 digits\" CR CR

.\" ✅ Words with loops mastered!\" CR CR

\ =============================================================================
\ LESSON 6: Advanced Word Patterns
\ =============================================================================
.\" LESSON 6: Advanced Patterns\" CR
.\" ---------------------------\" CR

.\" More sophisticated word design patterns\" CR CR

\ Recursive word (Fibonacci)
: FIBONACCI 
  DUP 2 < IF 
    \ Base cases: fib(0)=0, fib(1)=1
  ELSE 
    DUP 1 - FIBONACCI 
    SWAP 2 - FIBONACCI + 
  THEN 
;

\ Word that modifies its input based on conditions
: CLAMP 
  \ Takes: value min max -- clamped_value
  ROT             \ max min value
  DUP 2 PICK < IF \ value < min?
    DROP NIP      \ use min
  ELSE 
    OVER > IF     \ value > max?
      NIP         \ use max  
    ELSE 
      SWAP DROP   \ use value
    THEN 
  THEN 
;

\ Word that works with ranges
: IN-RANGE 
  \ Takes: value min max -- flag
  ROT DUP ROT     \ min value value max
  <= SWAP         \ min (value<=max) value
  ROT <=          \ (value<=max) (min<=value)
  AND 
;

.\" Testing advanced patterns:\" CR
5 FIBONACCI . .\" fib(5) = 5\" CR
8 FIBONACCI . .\" fib(8) = 21\" CR
150 0 100 CLAMP . .\" clamp(150, 0, 100) = 100\" CR
-10 0 100 CLAMP . .\" clamp(-10, 0, 100) = 0\" CR
50 0 100 CLAMP . .\" clamp(50, 0, 100) = 50\" CR
50 0 100 IN-RANGE . .\" 50 in [0,100]? true\" CR
150 0 100 IN-RANGE . .\" 150 in [0,100]? false\" CR CR

.\" ✅ Advanced patterns mastered!\" CR CR

\ =============================================================================
\ LESSON 7: Word Documentation and Style
\ =============================================================================
.\" LESSON 7: Good Word Style\" CR
.\" -------------------------\" CR

.\" Good words have clear names and well-defined purposes\" CR CR

\ Well-named utility words
: SQUARE-ROOT 
  \ Approximate integer square root
  DUP 1 SWAP 
  BEGIN 
    2DUP <= 
  WHILE 
    2DUP + 2 / 
    DUP DUP * 
    4 PICK > IF 
      ROT SWAP DROP 
    ELSE 
      ROT DROP SWAP 
    THEN 
  REPEAT 
  DROP NIP 
;

\ Word with clear single responsibility
: IS-PERFECT-SQUARE 
  SQUARE-ROOT DUP * 
  = 
;

\ Word that handles edge cases
: SAFE-DIVIDE 
  DUP 0= IF 
    2DROP 0     \ return 0 for division by zero
  ELSE 
    / 
  THEN 
;

.\" Testing well-designed words:\" CR
16 SQUARE-ROOT . .\" sqrt(16) = 4\" CR
25 IS-PERFECT-SQUARE . .\" 25 is perfect square? true\" CR
26 IS-PERFECT-SQUARE . .\" 26 is perfect square? false\" CR
10 2 SAFE-DIVIDE . .\" 10/2 = 5\" CR
10 0 SAFE-DIVIDE . .\" 10/0 = 0 (safe)\" CR CR

.\" ✅ Good word style learned!\" CR CR

\ =============================================================================
\ VALIDATION / CONGRATULATIONS
\ =============================================================================
.\" 🎉 CONGRATULATIONS! 🎉\" CR
.\" You've mastered word definitions in Forth!\" CR CR
.\" What you learned:\" CR
.\" • Creating simple words with : name ... ; syntax\" CR
.\" • Building multi-operation words\" CR
.\" • Composing words by calling other words\" CR
.\" • Adding conditional logic to words\" CR
.\" • Including loops in word definitions\" CR
.\" • Advanced patterns like recursion and range checking\" CR
.\" • Best practices for word design and naming\" CR CR
.\" Next: Try examples/intermediate/03_file_operations.forth\" CR
.\" You can now build complex programs from simple, reusable parts!\" CR