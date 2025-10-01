\ =============================================================================
\ Advanced Recursive Algorithms - Advanced Level  
\ =============================================================================
\ Learn advanced recursive programming techniques in Forth, including
\ mathematical algorithms, tree traversal, and dynamic programming concepts.
\
\ HOW TO RUN: cargo run -- examples/advanced/01_recursive_algorithms.forth
\ ALSO USED AS: System test for recursive word definition robustness
\ =============================================================================

.\" Advanced Recursive Algorithms!\" CR CR

\ =============================================================================
\ LESSON 1: Mathematical Recursion
\ =============================================================================
.\" LESSON 1: Mathematical Recursion\" CR
.\" --------------------------------\" CR

.\" The power of recursive thinking - problems that solve themselves!\" CR CR

\ Classic factorial implementation
: FACTORIAL ( n -- n! )
  DUP 1 <= IF 
    DROP 1 
  ELSE 
    DUP 1 - FACTORIAL * 
  THEN ;

.\" Testing factorial:\" CR
0 FACTORIAL . .\" (0! = 1)\" CR
1 FACTORIAL . .\" (1! = 1)\" CR
5 FACTORIAL . .\" (5! = 120)\" CR
7 FACTORIAL . .\" (7! = 5040)\" CR CR

\ Fibonacci sequence - classic recursive approach
: FIBONACCI ( n -- fib-n )
  DUP 2 < IF 
    \ Base cases: fib(0) = 0, fib(1) = 1
  ELSE 
    DUP 1 - FIBONACCI 
    SWAP 2 - FIBONACCI + 
  THEN ;

.\" Testing Fibonacci sequence:\" CR
0 FIBONACCI . .\" (fib(0) = 0)\" CR
1 FIBONACCI . .\" (fib(1) = 1)\" CR  
5 FIBONACCI . .\" (fib(5) = 5)\" CR
8 FIBONACCI . .\" (fib(8) = 21)\" CR CR

.\" ✅ Mathematical recursion mastered!\" CR CR

\ =============================================================================
\ LESSON 2: Number Theory Algorithms
\ =============================================================================
.\" LESSON 2: Number Theory Algorithms\" CR
.\" ----------------------------------\" CR

\ Greatest Common Divisor using Euclidean algorithm
: GCD ( a b -- gcd )
  DUP 0= IF 
    DROP 
  ELSE 
    TUCK MOD GCD 
  THEN ;

.\" Testing GCD (Euclidean algorithm):\" CR
48 18 GCD . .\" GCD(48, 18) = 6\" CR
100 25 GCD . .\" GCD(100, 25) = 25\" CR
17 13 GCD . .\" GCD(17, 13) = 1\" CR CR

\ Power function using recursive multiplication
: POWER ( base exp -- result )
  DUP 0= IF 
    2DROP 1 
  ELSE 
    DUP 1 = IF 
      DROP 
    ELSE 
      DUP 2 / OVER SWAP POWER 
      DUP * 
      SWAP 2 MOD IF 
        ROT * 
      ELSE 
        SWAP DROP 
      THEN 
    THEN 
  THEN ;

.\" Testing power function:\" CR
2 8 POWER . .\" 2^8 = 256\" CR
3 4 POWER . .\" 3^4 = 81\" CR
5 3 POWER . .\" 5^3 = 125\" CR CR

.\" ✅ Number theory algorithms implemented!\" CR CR

\ =============================================================================
\ LESSON 3: List Processing Algorithms
\ =============================================================================
.\" LESSON 3: List Processing Algorithms\" CR
.\" ------------------------------------\" CR

\ Sum all numbers from 1 to n
: SUM-TO-N ( n -- sum )
  DUP 0<= IF 
    DROP 0 
  ELSE 
    DUP 1 - SUM-TO-N + 
  THEN ;

.\" Testing sum-to-n:\" CR
5 SUM-TO-N . .\" Sum 1..5 = 15\" CR
10 SUM-TO-N . .\" Sum 1..10 = 55\" CR CR

\ Count digits in a number
: COUNT-DIGITS ( n -- count )
  DUP ABS 
  DUP 10 < IF 
    DROP 1 
  ELSE 
    10 / COUNT-DIGITS 1 + 
  THEN ;

.\" Testing digit counting:\" CR
123 COUNT-DIGITS . .\" 123 has 3 digits\" CR
7 COUNT-DIGITS . .\" 7 has 1 digit\" CR
-456 COUNT-DIGITS . .\" -456 has 3 digits\" CR CR

\ Reverse the digits of a number
: REVERSE-NUMBER ( n -- reversed )
  0 SWAP 
  BEGIN 
    DUP 0> 
  WHILE 
    10 /MOD 
    ROT 10 * + SWAP 
  REPEAT 
  DROP ;

.\" Testing number reversal:\" CR
123 REVERSE-NUMBER . .\" 123 reversed = 321\" CR
456 REVERSE-NUMBER . .\" 456 reversed = 654\" CR CR

.\" ✅ List processing algorithms mastered!\" CR CR

\ =============================================================================
\ LESSON 4: Advanced Mathematical Functions
\ =============================================================================
.\" LESSON 4: Advanced Mathematical Functions\" CR
.\" -----------------------------------------\" CR

\ Integer square root using binary search
: SQRT-INT ( n -- sqrt )
  DUP 0= IF 
    EXIT 
  THEN 
  DUP 1 SWAP 
  BEGIN 
    2DUP <= 
  WHILE 
    2DUP + 2 / 
    DUP DUP * 
    4 PICK < IF 
      ROT DROP SWAP 
    ELSE 
      4 PICK > IF 
        ROT SWAP DROP 
      ELSE 
        ROT ROT 2DROP EXIT 
      THEN 
    THEN 
  REPEAT 
  DROP NIP ;

.\" Testing integer square root:\" CR
16 SQRT-INT . .\" sqrt(16) = 4\" CR
25 SQRT-INT . .\" sqrt(25) = 5\" CR
30 SQRT-INT . .\" sqrt(30) = 5\" CR CR

\ Check if a number is prime (recursive trial division)
: IS-PRIME-HELPER ( n divisor -- flag )
  DUP DUP * 
  2 PICK > IF 
    2DROP -1 
  ELSE 
    2DUP MOD 0= IF 
      2DROP 0 
    ELSE 
      1 + IS-PRIME-HELPER 
    THEN 
  THEN ;

: IS-PRIME ( n -- flag )
  DUP 2 < IF 
    DROP 0 
  ELSE 
    DUP 2 = IF 
      DROP -1 
    ELSE 
      2 IS-PRIME-HELPER 
    THEN 
  THEN ;

.\" Testing prime checking:\" CR
17 IS-PRIME . .\" 17 is prime (true = -1)\" CR
18 IS-PRIME . .\" 18 is not prime (false = 0)\" CR
23 IS-PRIME . .\" 23 is prime\" CR CR

.\" ✅ Advanced mathematical functions implemented!\" CR CR

\ =============================================================================
\ LESSON 5: Tree-Like Recursive Structures
\ =============================================================================
.\" LESSON 5: Tree-Like Recursive Structures\" CR
.\" ----------------------------------------\" CR

\ Binomial coefficient using Pascal's triangle recursion
: BINOMIAL ( n k -- C(n,k) )
  2DUP = IF 
    2DROP 1 
  ELSE 
    DUP 0= IF 
      2DROP 1 
    ELSE 
      OVER 0= IF 
        2DROP 0 
      ELSE 
        2DUP 1 - SWAP 1 - SWAP BINOMIAL 
        ROT ROT 1 - BINOMIAL + 
      THEN 
    THEN 
  THEN ;

.\" Testing binomial coefficients:\" CR
5 2 BINOMIAL . .\" C(5,2) = 10\" CR
6 3 BINOMIAL . .\" C(6,3) = 20\" CR
4 4 BINOMIAL . .\" C(4,4) = 1\" CR CR

\ Generate triangular numbers recursively
: TRIANGULAR ( n -- T(n) )
  DUP 0<= IF 
    DROP 0 
  ELSE 
    DUP 1 - TRIANGULAR + 
  THEN ;

.\" Testing triangular numbers:\" CR
5 TRIANGULAR . .\" T(5) = 15\" CR
8 TRIANGULAR . .\" T(8) = 36\" CR CR

.\" ✅ Tree-like recursive structures mastered!\" CR CR

\ =============================================================================
\ LESSON 6: Performance Optimization Techniques
\ =============================================================================
.\" LESSON 6: Performance Optimization\" CR
.\" ----------------------------------\" CR

\ Tail-recursive factorial (more efficient)
: FACTORIAL-TAIL-HELPER ( n acc -- result )
  OVER 1 <= IF 
    NIP 
  ELSE 
    OVER * SWAP 1 - SWAP FACTORIAL-TAIL-HELPER 
  THEN ;

: FACTORIAL-TAIL ( n -- n! )
  1 FACTORIAL-TAIL-HELPER ;

.\" Testing tail-recursive factorial:\" CR
6 FACTORIAL-TAIL . .\" 6! = 720\" CR
8 FACTORIAL-TAIL . .\" 8! = 40320\" CR CR

\ Fibonacci with memoization concept (using stack)
: FIB-OPTIMIZED ( n -- fib-n )
  DUP 2 < IF 
    EXIT 
  THEN 
  0 1 ROT 1 - 0 DO 
    OVER + SWAP 
  LOOP 
  DROP ;

.\" Testing optimized Fibonacci:\" CR
10 FIB-OPTIMIZED . .\" fib(10) = 55\" CR
15 FIB-OPTIMIZED . .\" fib(15) = 610\" CR CR

.\" ✅ Performance optimization techniques learned!\" CR CR

\ =============================================================================
\ VALIDATION / CONGRATULATIONS
\ =============================================================================
.\" 🎉 CONGRATULATIONS! 🎉\" CR
.\" You've mastered advanced recursive algorithms in Forth!\" CR CR
.\" What you learned:\" CR
.\" • Mathematical recursion (factorial, Fibonacci)\" CR
.\" • Number theory algorithms (GCD, primality testing)\" CR
.\" • List processing with recursive approaches\" CR
.\" • Advanced mathematical functions\" CR
.\" • Tree-like recursive structures\" CR
.\" • Performance optimization for recursive code\" CR CR
.\" Next: Try examples/advanced/02_word_composition.forth\" CR
.\" These algorithms form the foundation for complex system development!\" CR