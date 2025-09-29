\ Error condition and robustness testing for rForth control structures
\ Tests system behavior under malformed input and error conditions

CR
." === rForth Error Conditions and Robustness Test ===" CR

\ Test 1: Stack underflow conditions
." Test 1: Stack underflow scenarios" CR
\ These should be handled gracefully
\ Note: Actual underflow tests would need to be in separate executions
." Stack underflow tests require individual execution" CR

\ Test 2: Control structure mismatch testing
." Test 2: Well-formed control structures only" CR
\ Note: Malformed structures would cause compilation errors
." Testing only well-formed structures (malformed would break compilation)" CR

\ Test 3: Deep nesting that approaches limits
." Test 3: Near-limit nesting depths" CR
\ Test with 15 levels (just under MAX_CALL_DEPTH of 16)
1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF
  ." 15-level deep nesting successful" CR
THEN THEN THEN THEN THEN THEN THEN THEN THEN THEN THEN THEN THEN THEN THEN

\ Test 4: Loop stack near-limit testing  
." Test 4: Near-limit loop nesting" CR
\ Test with 15 nested loops (just under MAX_LOOP_DEPTH of 16)
2 0 DO 2 0 DO 2 0 DO 2 0 DO 2 0 DO 2 0 DO 2 0 DO 2 0 DO 2 0 DO 2 0 DO 
2 0 DO 2 0 DO 2 0 DO 2 0 DO 2 0 DO
  ." Deep loop nesting successful" CR
LOOP LOOP LOOP LOOP LOOP LOOP LOOP LOOP LOOP LOOP LOOP LOOP LOOP LOOP LOOP

\ Test 5: Instruction memory stress
." Test 5: Instruction memory allocation stress" CR
\ Generate many instructions to test memory limits
100 0 DO
  I 7 MOD IF
    I 3 MOD IF
      I 2 MOD IF
        I .
      ELSE
        I 1 + .
      THEN
    ELSE
      I 5 MOD IF
        I 2 * .
      THEN
    THEN
  THEN
LOOP
CR

\ Test 6: Rapid allocation/deallocation patterns
." Test 6: Rapid control structure allocation" CR
1000 0 DO
  I 2 MOD IF
    I 4 MOD IF THEN
  ELSE
    I 8 MOD IF THEN
  THEN
LOOP
." Rapid allocation test complete" CR

\ Test 7: Complex branching under stress
." Test 7: Complex branching patterns" CR
50 0 DO
  I 10 MOD
  0 OF ." A" ENDOF
  1 OF ." B" ENDOF  
  2 OF ." C" ENDOF
  3 OF ." D" ENDOF
  4 OF ." E" ENDOF
  5 OF ." F" ENDOF
  6 OF ." G" ENDOF
  7 OF ." H" ENDOF
  8 OF ." I" ENDOF
  9 OF ." J" ENDOF
  ." X"
ENDCASE
LOOP
CR

\ Test 8: Recovery after boundary conditions
." Test 8: System recovery testing" CR
\ Test system state after various operations
DEPTH ." Stack depth before: " . CR
42 ." Marker value: " . CR
DEPTH ." Stack depth after marker: " . CR

\ Test 9: Memory consistency under stress
." Test 9: Memory consistency verification" CR
\ Perform operations that might stress memory management
0 \ Accumulator
100 0 DO
  50 0 DO
    I J + OVER + 
  LOOP
  NIP
LOOP
." Memory consistency result: " . CR

\ Test 10: Instruction pointer integrity
." Test 10: Instruction pointer integrity test" CR
\ Complex control flow that tests IP management
20 0 DO
  I 3 MOD IF
    I 5 MOD IF
      I 7 MOD IF
        ." Complex"
      ELSE
        ." Branch"
      THEN
    ELSE
      ." Pattern"
    THEN
  ELSE
    ." Test"
  THEN
LOOP
CR

\ Test 11: Loop index integrity under stress
." Test 11: Loop index integrity verification" CR
5 0 DO
  I . ." = outer, "
  3 0 DO
    J . ." = J, " I . ." = I | "
  LOOP
  CR
LOOP

\ Test 12: Control stack integrity
." Test 12: Control stack integrity test" CR
\ Verify control stack remains consistent
10 0 DO
  I 2 MOD IF
    5 0 DO
      J I + .
    LOOP
  ELSE
    3 0 DO
      I .
    LOOP
  THEN
LOOP
CR

\ Test 13: Compilation stress with many branches
." Test 13: Compilation stress test" CR
100 0 DO
  I 16 MOD
  15 0 DO
    OVER I = IF
      I .
      LEAVE
    THEN
  LOOP
  DROP
LOOP
CR

." === Error Conditions and Robustness Test Complete ===" CR
DEPTH ." Final stack depth should be 0: " . CR