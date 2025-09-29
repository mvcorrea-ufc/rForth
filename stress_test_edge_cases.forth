\ Comprehensive edge case and boundary testing for rForth control structures
\ Tests system limits and graceful failure modes

CR
." === rForth Edge Cases and Boundary Stress Test ===" CR

\ Test 1: Empty control structures
." Test 1: Empty control structures" CR
1 IF THEN ." Empty IF/THEN passed" CR
0 IF THEN ." Empty IF/THEN (false) passed" CR
1 IF ELSE THEN ." Empty IF/ELSE/THEN passed" CR

\ Test 2: Empty loops
." Test 2: Empty loops" CR
5 0 DO LOOP ." Empty DO/LOOP passed" CR
10 5 DO LOOP ." Empty DO/LOOP range passed" CR

\ Test 3: Single iteration loops
." Test 3: Single iteration loops" CR
1 0 DO I . LOOP ." Single iteration" CR

\ Test 4: Zero iteration loops (equal bounds)
." Test 4: Zero iteration loops" CR
5 5 DO I . LOOP ." Should not execute" CR
9999 . ." <-- Marker after zero loop" CR

\ Test 5: Negative loop increments (using +LOOP)
." Test 5: Negative increment loops" CR
0 10 DO I . -2 +LOOP CR

\ Test 6: Large iteration counts (performance stress)
." Test 6: Large iteration counts" CR
1000 0 DO LOOP ." 1000 iterations complete" CR
10000 0 DO LOOP ." 10000 iterations complete" CR

\ Test 7: Extreme values for loop bounds
." Test 7: Extreme loop bounds" CR
32767 32766 DO I . LOOP ." Max positive bound" CR
-32767 -32768 DO I . LOOP ." Min negative bound" CR

\ Test 8: Mixed positive/negative bounds
." Test 8: Mixed positive/negative bounds" CR
5 -5 DO I . 2 +LOOP CR

\ Test 9: LEAVE in various nesting contexts
." Test 9: LEAVE stress test" CR
10 0 DO
  5 0 DO
    I J + 7 = IF LEAVE THEN
    I . J . ." | "
  LOOP
  ." Outer continues " I . CR
LOOP

\ Test 10: Control structure with stack underflow conditions
." Test 10: Stack edge cases" CR
\ Note: These test proper stack error handling
1 IF 42 THEN ." IF with minimal stack" CR

\ Test 11: Boundary testing for instruction pointer
." Test 11: Complex branching patterns" CR
10 0 DO
  I 2 MOD IF
    I 3 MOD IF
      ." A"
    ELSE
      ." B"
    THEN
  ELSE
    I 5 MOD IF
      ." C"
    ELSE
      ." D"  
    THEN
  THEN
LOOP
CR

\ Test 12: Stack depth during deep nesting
." Test 12: Stack depth monitoring" CR
DEPTH ." Initial depth: " . CR
10 0 DO
  I
  5 0 DO
    J I +
    2 0 DO
      K J I + +
    LOOP
    DROP
  LOOP
  DROP
LOOP
DEPTH ." Final depth: " . CR

\ Test 13: Memory stress with large loop ranges
." Test 13: Memory allocation stress" CR
100 0 DO
  50 0 DO
    \ Stress test with nested operations but minimal stack usage
    DROP
  LOOP
LOOP
." Memory stress complete" CR

\ Test 14: Control flow with maximum +LOOP increments
." Test 14: Maximum +LOOP increments" CR
0 32767 DO I . 16383 +LOOP CR

\ Test 15: Rapid control structure creation/destruction
." Test 15: Rapid control structure cycling" CR
100 0 DO
  I 2 MOD IF
    I 3 MOD IF ." X" ELSE ." Y" THEN
  ELSE
    ." Z"
  THEN
LOOP
CR

." === Edge Cases and Boundary Test Complete ===" CR
DEPTH ." Final stack depth: " . CR