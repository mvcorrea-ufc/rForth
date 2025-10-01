\ =============================================================================
\ Loops and Repetition - Beginner Level
\ =============================================================================
\ Learn how to repeat actions efficiently using Forth's powerful loop
\ constructs. Master DO/LOOP patterns, loop indices, and iteration control
\ for processing data and automating repetitive tasks.
\
\ HOW TO RUN: cargo run -- examples/beginner/04_loops.forth
\ ALSO USED AS: System test for basic loop functionality validation
\ =============================================================================

.\" Loops and Repetition!\" CR CR

\ =============================================================================
\ LESSON 1: Basic DO/LOOP Structure
\ =============================================================================
.\" LESSON 1: Basic DO/LOOP\" CR
.\" -----------------------\" CR

.\" DO/LOOP repeats code a specific number of times\" CR
.\" Format: limit start DO ... LOOP\" CR CR

.\" Example 1: Count from 0 to 4\" CR
.\" Counting: \" 
5 0 DO I . LOOP CR

.\" Example 2: Count from 1 to 5\" CR  
.\" Counting 1-5: \"
6 1 DO I . LOOP CR

.\" Example 3: Simple multiplication table for 3\" CR
.\" 3 times table: \"
6 1 DO I 3 * . LOOP CR CR

.\" ✅ Basic DO/LOOP mastered!\" CR CR

\ =============================================================================
\ LESSON 2: Understanding Loop Index (I)
\ =============================================================================
.\" LESSON 2: Loop Index (I)\" CR
.\" ------------------------\" CR

.\" 'I' gives you the current loop counter value\" CR CR

.\" Example 1: Showing loop progress\" CR
.\" Loop progress: \"
5 0 DO 
  .\" Step \" I . .\" of 5\" CR 
LOOP CR

.\" Example 2: Using index in calculations\" CR
.\" Squares: \"
6 1 DO 
  I .\" squared is \" I DUP * . CR 
LOOP CR

.\" Example 3: Countdown\" CR
.\" Countdown: \"
1 11 DO 
  I . 
LOOP .\" Blast off!\" CR CR

.\" ✅ Loop index (I) mastered!\" CR CR

\ =============================================================================
\ LESSON 3: Different Loop Ranges
\ =============================================================================
.\" LESSON 3: Different Ranges\" CR
.\" --------------------------\" CR

.\" You can loop with any start and end values\" CR CR

.\" Example 1: Loop from 10 to 15\" CR
.\" Range 10-15: \"
16 10 DO I . LOOP CR

.\" Example 2: Large numbers\" CR
.\" Big numbers: \"
105 100 DO I . LOOP CR

.\" Example 3: Using variables for limits\" CR
3 \ start value
8 \ end value
.\" Variable range 3-8: \"
DO I . LOOP CR CR

.\" ✅ Different ranges mastered!\" CR CR

\ =============================================================================
\ LESSON 4: Step Size with +LOOP
\ =============================================================================
.\" LESSON 4: Custom Step Size\" CR
.\" --------------------------\" CR

.\" +LOOP lets you control how much to increment each time\" CR CR

.\" Example 1: Count by 2s\" CR
.\" Even numbers 0-10: \"
11 0 DO I . 2 +LOOP CR

.\" Example 2: Count by 3s\" CR
.\" Multiples of 3: \"
16 0 DO I . 3 +LOOP CR

.\" Example 3: Countdown by 2s\" CR
.\" Countdown by 2s: \"
0 10 DO I . -2 +LOOP CR CR

.\" ✅ Custom step sizes mastered!\" CR CR

\ =============================================================================
\ LESSON 5: Nested Loops
\ =============================================================================
.\" LESSON 5: Nested Loops\" CR
.\" ----------------------\" CR

.\" You can put loops inside loops for complex patterns\" CR CR

.\" Example 1: Simple multiplication table\" CR
.\" Multiplication table:\" CR
4 1 DO 
  4 1 DO 
    I J * 3 .R SPACE
  LOOP 
  CR 
LOOP CR

.\" Example 2: Pattern printing\" CR
.\" Number pattern:\" CR
4 1 DO 
  I 1 DO 
    J . 
  LOOP 
  CR 
LOOP CR

.\" Example 3: Coordinates\" CR
.\" Coordinates:\" CR
3 0 DO 
  3 0 DO 
    .\" (\" I . .\" ,\" J . .\" ) \"
  LOOP 
  CR 
LOOP CR

.\" ✅ Nested loops mastered!\" CR CR

\ =============================================================================
\ LESSON 6: Loop Control with LEAVE
\ =============================================================================
.\" LESSON 6: Early Exit with LEAVE\" CR
.\" -------------------------------\" CR

.\" LEAVE lets you exit a loop early when a condition is met\" CR CR

.\" Example 1: Find first number divisible by 7\" CR
.\" Finding first multiple of 7: \"
100 0 DO 
  I 7 MOD 0= IF 
    I . .\" found!\" CR 
    LEAVE 
  THEN 
LOOP CR

.\" Example 2: Stop at specific condition\" CR
.\" Counting until we hit 13: \"
20 0 DO 
  I . 
  I 13 = IF LEAVE THEN 
LOOP .\" stopped!\" CR CR

.\" Example 3: Search and stop\" CR
.\" Looking for 42: \"
50 0 DO 
  I 42 = IF 
    .\" Found 42 at position \" I . CR 
    LEAVE 
  THEN 
LOOP CR

.\" ✅ LEAVE for early exit mastered!\" CR CR

\ =============================================================================
\ LESSON 7: Practical Loop Examples
\ =============================================================================
.\" LESSON 7: Practical Examples\" CR
.\" ----------------------------\" CR

.\" Example 1: Sum numbers 1 to 10\" CR
0 \ accumulator
11 1 DO 
  I + 
LOOP 
.\" Sum 1-10 = \" . CR

.\" Example 2: Calculate factorial of 5\" CR
1 \ accumulator  
6 1 DO 
  I * 
LOOP 
.\" 5! = \" . CR

.\" Example 3: Count vowels (simulate with numbers)\" CR
\ Let's count 'vowel-like' numbers (1,5,9) in range 1-20
0 \ counter
21 1 DO 
  I DUP 1 = SWAP DUP 5 = SWAP 9 = OR OR IF 
    1 + 
  THEN 
LOOP 
.\" Vowel-like numbers found: \" . CR

.\" Example 4: Find perfect squares up to 100\" CR
.\" Perfect squares up to 100: \"
11 1 DO 
  I DUP * DUP 100 <= IF 
    . 
  ELSE 
    DROP LEAVE 
  THEN 
LOOP CR CR

.\" ✅ Practical examples completed!\" CR CR

\ =============================================================================
\ LESSON 8: Performance Tips
\ =============================================================================
.\" LESSON 8: Performance Tips\" CR
.\" --------------------------\" CR

.\" Tip 1: Keep loop bodies simple for better performance\" CR
.\" Tip 2: Use LEAVE to avoid unnecessary iterations\" CR
.\" Tip 3: Consider the step size for efficiency\" CR
.\" Tip 4: Minimize stack operations inside loops\" CR CR

.\" Example: Efficient vs inefficient patterns\" CR
.\" Efficient - calculate outside loop when possible\" CR
10 \ constant value calculated once
6 0 DO 
  I OVER + . 
LOOP DROP CR

.\" Better than recalculating the same value each iteration\" CR

.\" ✅ Performance tips learned!\" CR CR

\ =============================================================================
\ VALIDATION / CONGRATULATIONS
\ =============================================================================
.\" 🎉 CONGRATULATIONS! 🎉\" CR
.\" You've mastered loops and repetition in Forth!\" CR CR
.\" What you learned:\" CR
.\" • Basic DO/LOOP structure for counting\" CR
.\" • Using loop index (I) for calculations\" CR
.\" • Different loop ranges and limits\" CR
.\" • Custom step sizes with +LOOP\" CR
.\" • Nested loops for complex patterns\" CR
.\" • Early exit with LEAVE\" CR
.\" • Practical applications and patterns\" CR
.\" • Performance optimization tips\" CR CR
.\" Next: Try examples/intermediate/01_control_structures.forth\" CR
.\" You can now automate repetitive tasks efficiently!\" CR