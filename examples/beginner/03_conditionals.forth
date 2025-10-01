\ =============================================================================
\ Conditionals and Logic - Beginner Level
\ =============================================================================
\ Learn how to make decisions in your Forth programs using IF/THEN/ELSE
\ structures. Master comparison operations and boolean logic for smart
\ program control.
\
\ HOW TO RUN: cargo run -- examples/beginner/03_conditionals.forth
\ ALSO USED AS: System test for basic conditional logic validation
\ =============================================================================

.\" Conditionals and Logic!\" CR CR

\ =============================================================================
\ LESSON 1: Basic Comparisons
\ =============================================================================
.\" LESSON 1: Basic Comparisons\" CR
.\" ---------------------------\" CR

.\" Forth uses comparison words that leave true (-1) or false (0) on the stack\" CR CR

.\" Testing equality:\" CR
5 5 = . .\" 5 equals 5? Result: -1 (true)\" CR
3 7 = . .\" 3 equals 7? Result: 0 (false)\" CR CR

.\" Testing inequality:\" CR
5 3 <> . .\" 5 not equal to 3? Result: -1 (true)\" CR
4 4 <> . .\" 4 not equal to 4? Result: 0 (false)\" CR CR

.\" Testing greater/less than:\" CR
8 5 > . .\" 8 greater than 5? Result: -1 (true)\" CR
3 9 > . .\" 3 greater than 9? Result: 0 (false)\" CR
2 7 < . .\" 2 less than 7? Result: -1 (true)\" CR
8 4 < . .\" 8 less than 4? Result: 0 (false)\" CR CR

.\" Testing greater/less than or equal:\" CR
5 5 >= . .\" 5 >= 5? Result: -1 (true)\" CR
3 3 <= . .\" 3 <= 3? Result: -1 (true)\" CR
7 4 >= . .\" 7 >= 4? Result: -1 (true)\" CR
2 6 <= . .\" 2 <= 6? Result: -1 (true)\" CR CR

.\" ✅ Basic comparisons mastered!\" CR CR

\ =============================================================================
\ LESSON 2: Simple IF/THEN Structures
\ =============================================================================
.\" LESSON 2: Simple IF/THEN\" CR
.\" ------------------------\" CR

.\" IF/THEN executes code only when condition is true (non-zero)\" CR CR

.\" Example 1: Simple condition\" CR
5 3 > IF .\" 5 is greater than 3!\" CR THEN

.\" Example 2: Zero check\" CR
0 0= IF .\" The number is zero!\" CR THEN

.\" Example 3: Positive number check\" CR
42 0> IF .\" 42 is positive!\" CR THEN

.\" Example 4: Negative number check\" CR
-5 0< IF .\" -5 is negative!\" CR THEN CR

.\" ✅ Simple IF/THEN mastered!\" CR CR

\ =============================================================================
\ LESSON 3: IF/ELSE/THEN Structures  
\ =============================================================================
.\" LESSON 3: IF/ELSE/THEN\" CR
.\" ----------------------\" CR

.\" ELSE provides an alternative when the condition is false\" CR CR

.\" Example 1: Even or odd check\" CR
7 2 MOD 0= IF 
  .\" 7 is even\" CR 
ELSE 
  .\" 7 is odd\" CR 
THEN

12 2 MOD 0= IF 
  .\" 12 is even\" CR 
ELSE 
  .\" 12 is odd\" CR 
THEN CR

.\" Example 2: Age classification\" CR
25 DUP .\" Age: \" . 
18 >= IF 
  .\" - Adult\" CR 
ELSE 
  .\" - Minor\" CR 
THEN

15 DUP .\" Age: \" . 
18 >= IF 
  .\" - Adult\" CR 
ELSE 
  .\" - Minor\" CR 
THEN CR

.\" ✅ IF/ELSE/THEN mastered!\" CR CR

\ =============================================================================
\ LESSON 4: Nested Conditionals
\ =============================================================================
.\" LESSON 4: Nested Conditionals\" CR
.\" -----------------------------\" CR

.\" You can nest IF statements for complex decision making\" CR CR

.\" Example: Number classification\" CR
-5 DUP .\" Number: \" . 
DUP 0< IF 
  .\" is negative\" CR 
ELSE 
  DUP 0= IF 
    .\" is zero\" CR 
  ELSE 
    .\" is positive\" CR 
  THEN 
THEN DROP

0 DUP .\" Number: \" . 
DUP 0< IF 
  .\" is negative\" CR 
ELSE 
  DUP 0= IF 
    .\" is zero\" CR 
  ELSE 
    .\" is positive\" CR 
  THEN 
THEN DROP

42 DUP .\" Number: \" . 
DUP 0< IF 
  .\" is negative\" CR 
ELSE 
  DUP 0= IF 
    .\" is zero\" CR 
  ELSE 
    .\" is positive\" CR 
  THEN 
THEN DROP CR

.\" ✅ Nested conditionals mastered!\" CR CR

\ =============================================================================
\ LESSON 5: Boolean Logic Operations
\ =============================================================================
.\" LESSON 5: Boolean Logic\" CR
.\" -----------------------\" CR

.\" Forth provides logical operations for combining conditions\" CR CR

.\" AND operation (both must be true)\" CR
-1 -1 AND . .\" true AND true = -1 (true)\" CR
-1 0 AND . .\" true AND false = 0 (false)\" CR
0 -1 AND . .\" false AND true = 0 (false)\" CR
0 0 AND . .\" false AND false = 0 (false)\" CR CR

.\" OR operation (at least one must be true)\" CR
-1 -1 OR . .\" true OR true = -1 (true)\" CR
-1 0 OR . .\" true OR false = -1 (true)\" CR
0 -1 OR . .\" false OR true = -1 (true)\" CR
0 0 OR . .\" false OR false = 0 (false)\" CR CR

.\" XOR operation (exactly one must be true)\" CR
-1 -1 XOR . .\" true XOR true = 0 (false)\" CR
-1 0 XOR . .\" true XOR false = -1 (true)\" CR
0 -1 XOR . .\" false XOR true = -1 (true)\" CR
0 0 XOR . .\" false XOR false = 0 (false)\" CR CR

.\" INVERT operation (logical NOT)\" CR
-1 INVERT . .\" NOT true = 0 (false)\" CR
0 INVERT . .\" NOT false = -1 (true)\" CR CR

.\" ✅ Boolean logic mastered!\" CR CR

\ =============================================================================
\ LESSON 6: Practical Examples
\ =============================================================================
.\" LESSON 6: Practical Examples\" CR
.\" ----------------------------\" CR

.\" Example 1: Grade classifier\" CR
85 DUP .\" Score: \" . 
DUP 90 >= IF 
  .\" - Grade: A\" CR 
ELSE 
  DUP 80 >= IF 
    .\" - Grade: B\" CR 
  ELSE 
    DUP 70 >= IF 
      .\" - Grade: C\" CR 
    ELSE 
      DUP 60 >= IF 
        .\" - Grade: D\" CR 
      ELSE 
        .\" - Grade: F\" CR 
      THEN 
    THEN 
  THEN 
THEN DROP

.\" Example 2: Temperature check\" CR
75 DUP .\" Temperature: \" . .\" °F\" 
DUP 80 > IF 
  .\" - Hot!\" CR 
ELSE 
  DUP 60 < IF 
    .\" - Cold!\" CR 
  ELSE 
    .\" - Comfortable\" CR 
  THEN 
THEN DROP

.\" Example 3: Range validation\" CR
15 DUP .\" Value: \" . 
DUP 1 >= SWAP 100 <= AND IF 
  .\" - Within range [1-100]\" CR 
ELSE 
  .\" - Outside range [1-100]\" CR 
THEN

150 DUP .\" Value: \" . 
DUP 1 >= SWAP 100 <= AND IF 
  .\" - Within range [1-100]\" CR 
ELSE 
  .\" - Outside range [1-100]\" CR 
THEN CR

.\" ✅ Practical examples completed!\" CR CR

\ =============================================================================
\ VALIDATION / CONGRATULATIONS
\ =============================================================================
.\" 🎉 CONGRATULATIONS! 🎉\" CR
.\" You've mastered conditionals and logic in Forth!\" CR CR
.\" What you learned:\" CR
.\" • Comparison operations (=, <>, <, >, <=, >=)\" CR
.\" • Simple IF/THEN structures\" CR
.\" • IF/ELSE/THEN for alternative execution\" CR
.\" • Nested conditionals for complex decisions\" CR
.\" • Boolean logic operations (AND, OR, XOR, INVERT)\" CR
.\" • Practical decision-making patterns\" CR CR
.\" Next: Try examples/beginner/04_loops.forth\" CR
.\" You can now make your programs smart and responsive!\" CR