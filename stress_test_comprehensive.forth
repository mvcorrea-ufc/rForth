\ Comprehensive stress test that combines all test categories
\ Ultimate torture test for rForth control structures

CR
." ===============================================" CR
." === rForth COMPREHENSIVE STRESS TEST SUITE ===" CR  
." ===============================================" CR
CR

\ Test Suite 1: Maximum nesting depth exploration
." SUITE 1: MAXIMUM NESTING DEPTH EXPLORATION" CR
." ------------------------------------------" CR

\ Find the practical limit of IF nesting
." Test 1.1: Progressive IF nesting" CR
1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF
  ." 12-level IF nesting: PASS" CR
THEN THEN THEN THEN THEN THEN THEN THEN THEN THEN THEN THEN

\ Find the practical limit of loop nesting  
." Test 1.2: Progressive loop nesting" CR
3 0 DO 3 0 DO 3 0 DO 3 0 DO 3 0 DO 3 0 DO
  ." 6-level loop nesting: PASS" CR
LOOP LOOP LOOP LOOP LOOP LOOP

\ Test Suite 2: Mixed control structure stress
." SUITE 2: MIXED CONTROL STRUCTURE STRESS" CR
." ----------------------------------------" CR

." Test 2.1: IF inside maximum loop nesting" CR
4 0 DO
  3 0 DO
    2 0 DO
      I J K + + 5 > IF
        ." Deep condition met at " I . J . K . CR
      THEN
    LOOP
  LOOP
LOOP

." Test 2.2: Loops inside maximum IF nesting" CR
1 IF
  1 IF
    1 IF
      1 IF
        10 0 DO
          5 0 DO
            I J + .
          LOOP
        LOOP
        CR
      THEN
    THEN
  THEN
THEN

\ Test Suite 3: Boundary condition stress
." SUITE 3: BOUNDARY CONDITION STRESS" CR
." -----------------------------------" CR

." Test 3.1: Zero-iteration edge cases" CR
5 5 DO ." Should not print" LOOP
0 0 DO ." Should not print" LOOP  
1 0 DO ." Should print once: " I . LOOP CR

." Test 3.2: Large iteration stress" CR
50000 0 DO LOOP ." 50K iterations: PASS" CR

." Test 3.3: Negative increment stress" CR
0 20 DO I . -3 +LOOP CR

\ Test Suite 4: Stack management under stress
." SUITE 4: STACK MANAGEMENT STRESS" CR
." ---------------------------------" CR

." Test 4.1: Deep stack operations" CR
DEPTH ." Initial depth: " . CR
100 0 DO
  I                    \ Put I on stack
  50 0 DO  
    J I +              \ Complex stack operations
    25 0 DO
      K J I + + DROP   \ Create and consume stack items
    LOOP
    DROP
  LOOP
  DROP
LOOP
DEPTH ." Final depth: " . CR

\ Test Suite 5: Index variable stress test
." SUITE 5: INDEX VARIABLE STRESS TEST" CR
." ------------------------------------" CR

." Test 5.1: All four loop indices (I, J, K, L)" CR
5 0 DO
  4 0 DO
    3 0 DO  
      2 0 DO
        L . K . J . I . ." | "
      LOOP
    LOOP
    CR
  LOOP
  ." === Outer loop " I . " ===" CR
LOOP

\ Test Suite 6: Error recovery and robustness
." SUITE 6: ERROR RECOVERY AND ROBUSTNESS" CR
." ---------------------------------------" CR

." Test 6.1: Complex control flow patterns" CR
20 0 DO
  I 5 MOD
  0 OF ." A" 3 0 DO ." a" LOOP ENDOF
  1 OF ." B" 2 0 DO ." b" LOOP ENDOF
  2 OF ." C" 4 0 DO ." c" LOOP ENDOF
  3 OF ." D" 1 0 DO ." d" LOOP ENDOF
  4 OF ." E" 5 0 DO ." e" LOOP ENDOF
  ." X"
ENDCASE
LOOP
CR

\ Test Suite 7: Performance under maximum load
." SUITE 7: PERFORMANCE UNDER MAXIMUM LOAD" CR
." ----------------------------------------" CR

." Test 7.1: High-frequency branching" CR
10000 0 DO
  I 2 MOD IF
    I 4 MOD IF
      I 8 MOD IF THEN
    ELSE
      I 16 MOD IF THEN
    THEN
  ELSE
    I 32 MOD IF THEN
  THEN
LOOP
." High-frequency branching: PASS" CR

." Test 7.2: Maximum instruction throughput" CR
100000 0 DO LOOP
." Maximum throughput test: PASS" CR

\ Test Suite 8: Memory stress patterns
." SUITE 8: MEMORY STRESS PATTERNS" CR
." --------------------------------" CR

." Test 8.1: Rapid allocation/deallocation" CR
1000 0 DO
  10 0 DO
    5 0 DO
      I J K + + DROP
    LOOP
  LOOP
LOOP
." Rapid allocation/deallocation: PASS" CR

." Test 8.2: Complex nesting with calculations" CR
0 \ Accumulator
20 0 DO
  I
  15 0 DO
    J I +
    10 0 DO
      K J I + + +
    LOOP
    NIP
  LOOP
  +
LOOP
." Complex nesting calculation result: " . CR

\ Test Suite 9: Ultimate torture test
." SUITE 9: ULTIMATE TORTURE TEST" CR
." -------------------------------" CR

." Test 9.1: Everything combined" CR
10 0 DO
  I 3 MOD IF
    5 0 DO
      J 2 MOD IF
        3 0 DO
          K 4 MOD IF
            2 0 DO
              L K J I + + + .
            LOOP
          ELSE
            K .
          THEN
        LOOP
      ELSE
        J .
      THEN
    LOOP
  ELSE
    I .
  THEN
LOOP
CR

." Test 9.2: Final system integrity check" CR
DEPTH ." Final stack depth (should be 0): " . CR

CR
." ===============================================" CR
." === COMPREHENSIVE STRESS TEST COMPLETED ====="  CR
." ===============================================" CR