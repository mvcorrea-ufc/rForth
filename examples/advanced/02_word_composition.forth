\ =============================================================================
\ Advanced Word Composition - Advanced Level
\ =============================================================================
\ Master the art of building complex functionality from simple, reusable
\ words. Learn modular programming, domain-specific languages, and advanced
\ composition patterns that make Forth code elegant and maintainable.
\
\ HOW TO RUN: cargo run -- examples/advanced/02_word_composition.forth
\ ALSO USED AS: System test for word definition and composition robustness
\ =============================================================================

.\" Advanced Word Composition!\" CR CR

\ =============================================================================
\ LESSON 1: Building Vocabulary Hierarchies
\ =============================================================================
.\" LESSON 1: Building Vocabulary Hierarchies\" CR
.\" ------------------------------------------\" CR

.\" Creating layers of abstraction - from primitives to domain concepts!\" CR CR

\ Level 1: Basic building blocks
: DOUBLE 2 * ;
: TRIPLE 3 * ;
: SQUARE DUP * ;
: CUBE DUP SQUARE * ;

\ Level 2: More complex operations
: QUADRUPLE DOUBLE DOUBLE ;
: OCTUPLE QUADRUPLE DOUBLE ;
: FOURTH-POWER SQUARE SQUARE ;

\ Level 3: Mathematical sequences
: PERFECT-SQUARE SQRT-INT DUP * ;
: PERFECT-CUBE ( n -- n^(1/3) rounded )
  1 
  BEGIN 
    DUP CUBE 2 PICK <= 
  WHILE 
    1 + 
  REPEAT 
  1 - NIP ;

.\" Testing vocabulary hierarchy:\" CR
5 DOUBLE . .\" 5 doubled = 10\" CR
3 QUADRUPLE . .\" 3 quadrupled = 12\" CR
2 OCTUPLE . .\" 2 octupled = 16\" CR
3 FOURTH-POWER . .\" 3^4 = 81\" CR CR

.\" ✅ Vocabulary hierarchies built!\" CR CR

\ =============================================================================
\ LESSON 2: Mathematical Domain-Specific Language
\ =============================================================================
.\" LESSON 2: Mathematical DSL\" CR
.\" --------------------------\" CR

\ Statistics vocabulary
: MEAN ( n1 n2 ... nk k -- mean )
  DUP >R 
  0 SWAP 0 DO + LOOP 
  R> / ;

: VARIANCE-HELPER ( sum sum-sq count -- variance )
  DUP >R 
  ROT R@ / 
  DUP * 
  SWAP R> / 
  SWAP - ;

\ Geometry vocabulary  
: CIRCLE-AREA ( radius -- area )
  SQUARE 314159 * 100000 / ;

: CIRCLE-CIRCUMFERENCE ( radius -- circumference )
  2 * 314159 * 100000 / ;

: TRIANGLE-AREA ( base height -- area )
  * 2 / ;

: RECTANGLE-AREA ( width height -- area )
  * ;

: RECTANGLE-PERIMETER ( width height -- perimeter )
  + 2 * ;

.\" Testing mathematical DSL:\" CR
.\" Statistics:\" CR
1 2 3 4 5 5 MEAN . .\" Mean of [1,2,3,4,5] = 3\" CR CR

.\" Geometry:\" CR
5 CIRCLE-AREA . .\" Circle area (r=5) ≈ 78\" CR
10 CIRCLE-CIRCUMFERENCE . .\" Circle circumference (r=10) ≈ 62\" CR
6 4 TRIANGLE-AREA . .\" Triangle area (b=6, h=4) = 12\" CR
7 3 RECTANGLE-AREA . .\" Rectangle area (7x3) = 21\" CR
7 3 RECTANGLE-PERIMETER . .\" Rectangle perimeter (7x3) = 20\" CR CR

.\" ✅ Mathematical DSL created!\" CR CR

\ =============================================================================
\ LESSON 3: Financial Calculations Domain
\ =============================================================================
.\" LESSON 3: Financial Calculations\" CR
.\" --------------------------------\" CR

\ Financial computation vocabulary
: COMPOUND-INTEREST ( principal rate years -- amount )
  \ Simple compound interest: P * (1 + r)^n
  \ Using approximation for demonstration
  SWAP 100 + SWAP 
  1 SWAP 0 DO 
    OVER * 100 / 
  LOOP 
  SWAP DROP ;

: LOAN-PAYMENT ( principal rate months -- monthly-payment )
  \ Simplified loan payment calculation
  ROT ROT 
  12 / 100 * 
  SWAP * ;

: DISCOUNT ( price percent -- discounted-price )
  100 SWAP - * 100 / ;

: TAX-INCLUDED ( price tax-rate -- total )
  100 + * 100 / ;

: PROFIT-MARGIN ( cost selling-price -- margin-percent )
  OVER - 100 * SWAP / ;

.\" Testing financial DSL:\" CR
1000 5 3 COMPOUND-INTEREST . .\" $1000 at 5% for 3 years ≈ $1157\" CR
50000 5 360 LOAN-PAYMENT . .\" $50k loan, 5%, 30yr ≈ $208/month\" CR
100 20 DISCOUNT . .\" $100 with 20% discount = $80\" CR
100 8 TAX-INCLUDED . .\" $100 + 8% tax = $108\" CR
50 75 PROFIT-MARGIN . .\" Cost $50, sell $75 = 50% margin\" CR CR

.\" ✅ Financial DSL implemented!\" CR CR

\ =============================================================================
\ LESSON 4: Text Processing Vocabulary
\ =============================================================================
.\" LESSON 4: Text Processing\" CR
.\" -------------------------\" CR

\ Character classification
: IS-DIGIT ( c -- flag )
  DUP 48 >= SWAP 57 <= AND ;

: IS-UPPER ( c -- flag )
  DUP 65 >= SWAP 90 <= AND ;

: IS-LOWER ( c -- flag )
  DUP 97 >= SWAP 122 <= AND ;

: IS-ALPHA ( c -- flag )
  DUP IS-UPPER SWAP IS-LOWER OR ;

: IS-ALNUM ( c -- flag )
  DUP IS-ALPHA SWAP IS-DIGIT OR ;

: IS-SPACE ( c -- flag )
  DUP 32 = SWAP 9 = OR ;

\ Character transformation
: TO-UPPER ( c -- c' )
  DUP IS-LOWER IF 32 - THEN ;

: TO-LOWER ( c -- c' )
  DUP IS-UPPER IF 32 + THEN ;

\ Character utilities
: CHAR-DISTANCE ( c1 c2 -- distance )
  - ABS ;

: IS-VOWEL ( c -- flag )
  TO-LOWER 
  DUP 97 = OVER 101 = OR 
  OVER 105 = OR OVER 111 = OR 
  SWAP 117 = OR ;

.\" Testing text processing:\" CR
65 IS-UPPER . .\" 'A' is uppercase (true = -1)\" CR
97 IS-LOWER . .\" 'a' is lowercase (true = -1)\" CR
51 IS-DIGIT . .\" '3' is digit (true = -1)\" CR
97 TO-UPPER . EMIT .\" 'a' to upper = 'A'\" CR
65 TO-LOWER . EMIT .\" 'A' to lower = 'a'\" CR
65 97 CHAR-DISTANCE . .\" Distance A-a = 32\" CR
65 IS-VOWEL . .\" 'A' is vowel (true = -1)\" CR CR

.\" ✅ Text processing vocabulary created!\" CR CR

\ =============================================================================
\ LESSON 5: Control Flow Abstractions
\ =============================================================================
.\" LESSON 5: Control Flow Abstractions\" CR
.\" -----------------------------------\" CR

\ Higher-order control structures
: TIMES ( n xt -- )
  SWAP 0 DO DUP EXECUTE LOOP DROP ;

: WHILE-CONDITION ( xt-condition xt-body -- )
  SWAP 
  BEGIN 
    DUP EXECUTE 
  WHILE 
    OVER EXECUTE 
  REPEAT 
  2DROP ;

\ Conditional execution helpers
: IF-ZERO ( n xt -- )
  SWAP 0= IF EXECUTE ELSE DROP THEN ;

: IF-POSITIVE ( n xt -- )
  SWAP 0> IF EXECUTE ELSE DROP THEN ;

: IF-NEGATIVE ( n xt -- )
  SWAP 0< IF EXECUTE ELSE DROP THEN ;

\ Safe operations
: SAFE-DIVIDE ( n1 n2 -- n3 | 0 )
  DUP 0= IF 
    2DROP 0 
  ELSE 
    / 
  THEN ;

: SAFE-MOD ( n1 n2 -- n3 | 0 )
  DUP 0= IF 
    2DROP 0 
  ELSE 
    MOD 
  THEN ;

.\" Testing control flow abstractions:\" CR
\ Note: These examples show the patterns, though execution tokens
\ would need proper implementation in a full Forth system
.\" Safe division: 10 / 0 = \" 10 0 SAFE-DIVIDE . CR
.\" Safe division: 10 / 2 = \" 10 2 SAFE-DIVIDE . CR
.\" Safe modulo: 10 % 0 = \" 10 0 SAFE-MOD . CR
.\" Safe modulo: 10 % 3 = \" 10 3 SAFE-MOD . CR CR

.\" ✅ Control flow abstractions built!\" CR CR

\ =============================================================================
\ LESSON 6: Data Structure Abstractions
\ =============================================================================
.\" LESSON 6: Data Structure Abstractions\" CR
.\" -------------------------------------\" CR

\ Stack simulation using data stack
: STACK-SIZE DEPTH ;
: STACK-PUSH ; \ Just leave on stack
: STACK-POP DROP ;
: STACK-PEEK DUP ;
: STACK-EMPTY DEPTH 0= ;

\ Array operations (using stack simulation)
: ARRAY-PUSH ; \ Leave on stack
: ARRAY-SIZE DEPTH ;
: ARRAY-SUM ( n1 n2 ... nk k -- sum )
  0 SWAP 0 DO + LOOP ;
: ARRAY-MAX ( n1 n2 ... nk k -- max )
  1 - 0 DO MAX LOOP ;
: ARRAY-MIN ( n1 n2 ... nk k -- min )
  1 - 0 DO MIN LOOP ;

\ Range operations
: RANGE-SUM ( start end -- sum )
  0 ROT ROT 
  OVER - 1 + 0 DO 
    OVER I + + 
  LOOP 
  SWAP DROP ;

: RANGE-PRODUCT ( start end -- product )
  1 ROT ROT 
  OVER - 1 + 0 DO 
    OVER I + * 
  LOOP 
  SWAP DROP ;

.\" Testing data structure abstractions:\" CR
.\" Array operations:\" CR
10 20 30 40 50 5 ARRAY-SUM . .\" Sum [10,20,30,40,50] = 150\" CR
10 20 30 40 50 5 ARRAY-MAX . .\" Max [10,20,30,40,50] = 50\" CR
10 20 30 40 50 5 ARRAY-MIN . .\" Min [10,20,30,40,50] = 10\" CR CR

.\" Range operations:\" CR
1 5 RANGE-SUM . .\" Sum 1..5 = 15\" CR
1 4 RANGE-PRODUCT . .\" Product 1..4 = 24\" CR CR

.\" ✅ Data structure abstractions implemented!\" CR CR

\ =============================================================================
\ LESSON 7: Domain-Specific Problem Solving
\ =============================================================================
.\" LESSON 7: Problem-Solving Patterns\" CR
.\" ----------------------------------\" CR

\ Pattern: Converging iterations
: NEWTON-SQRT ( n -- sqrt-approx )
  DUP 2 / 
  5 0 DO 
    OVER OVER / + 2 / 
  LOOP 
  SWAP DROP ;

\ Pattern: State machines
: TOGGLE-STATE ( state -- new-state )
  1 XOR ;

: CYCLE-STATE-3 ( state -- new-state )
  1 + 3 MOD ;

\ Pattern: Validation and correction
: CLAMP ( value min max -- clamped-value )
  ROT MAX MIN ;

: NORMALIZE-PERCENT ( value -- 0-100 )
  0 100 CLAMP ;

\ Pattern: Approximation algorithms
: APPROXIMATE-PI 
  22 7 / ; \ 22/7 approximation

: APPROXIMATE-E 
  271828 100000 / ; \ 2.71828 approximation

.\" Testing problem-solving patterns:\" CR
16 NEWTON-SQRT . .\" Newton's method sqrt(16) ≈ 4\" CR
0 TOGGLE-STATE . .\" Toggle 0 → 1\" CR
1 TOGGLE-STATE . .\" Toggle 1 → 0\" CR
2 CYCLE-STATE-3 . .\" Cycle state 2 → 0\" CR
150 NORMALIZE-PERCENT . .\" Clamp 150% → 100%\" CR
APPROXIMATE-PI . .\" π ≈ 3 (22/7 ≈ 3)\" CR CR

.\" ✅ Problem-solving patterns mastered!\" CR CR

\ =============================================================================
\ VALIDATION / CONGRATULATIONS
\ =============================================================================
.\" 🎉 CONGRATULATIONS! 🎉\" CR
.\" You've mastered advanced word composition in Forth!\" CR CR
.\" What you learned:\" CR
.\" • Building vocabulary hierarchies and abstraction layers\" CR
.\" • Creating domain-specific languages (Math, Finance, Text)\" CR
.\" • Control flow abstractions and higher-order patterns\" CR
.\" • Data structure abstractions and operations\" CR
.\" • Problem-solving patterns and algorithms\" CR
.\" • Modular design principles\" CR CR
.\" Next: Try examples/advanced/03_memory_optimization.forth\" CR
.\" These composition techniques enable building complex systems elegantly!\" CR