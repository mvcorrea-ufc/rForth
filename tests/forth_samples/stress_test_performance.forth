\ Performance stress testing for rForth control structures
\ Measures execution performance under various load conditions

CR
." === rForth Performance Stress Test ===" CR

\ Test 1: High iteration count performance
." Test 1: High iteration count (100K iterations)" CR
100000 0 DO LOOP
." 100K empty loop completed" CR

\ Test 2: Nested loop performance
." Test 2: Nested loop performance (1K x 100)" CR
100 0 DO
  1000 0 DO LOOP
LOOP
." 1K x 100 nested loops completed" CR

\ Test 3: Control flow branching performance  
." Test 3: Control flow branching (10K branches)" CR
10000 0 DO
  I 2 MOD IF
    I 4 MOD IF THEN
  ELSE
    I 8 MOD IF THEN
  THEN
LOOP
." 10K branching operations completed" CR

\ Test 4: Stack operations under load
." Test 4: Stack operations performance" CR
0 \ Start with accumulator
10000 0 DO
  I + 
LOOP
." Stack accumulation result: " . CR

\ Test 5: Mixed control structures performance
." Test 5: Mixed control structures (nested IF in loops)" CR
1000 0 DO
  I 10 MOD IF
    I 5 MOD IF
      I 3 MOD IF
        I 2 MOD IF THEN
      THEN
    THEN
  THEN
LOOP
." Mixed control structures completed" CR

\ Test 6: Loop index access performance
." Test 6: Loop index access performance" CR
500 0 DO
  300 0 DO
    I J + DROP
  LOOP
LOOP
." Loop index access test completed" CR

\ Test 7: Memory allocation stress
." Test 7: Memory allocation stress test" CR
100 0 DO
  I 2 MOD IF
    100 0 DO
      I 3 MOD IF
        50 0 DO LOOP
      THEN
    LOOP
  THEN
LOOP
." Memory allocation stress completed" CR

\ Test 8: Instruction execution throughput
." Test 8: Instruction execution throughput" CR
50000 0 DO
  I 
  DROP
LOOP
." 50K instruction throughput test completed" CR

\ Test 9: Complex calculation performance
." Test 9: Complex calculation in loops" CR
0 \ Accumulator
1000 0 DO
  I 
  I *      \ Square
  I + +    \ Add original and square
LOOP
." Complex calculation result: " . CR

\ Test 10: Branch prediction stress
." Test 10: Branch prediction patterns" CR
10000 0 DO
  I 7 MOD IF
    I 11 MOD IF
      I 13 MOD IF THEN
    THEN
  THEN
LOOP
." Branch prediction test completed" CR

\ Test 11: Deep recursion simulation with loops
." Test 11: Deep recursion simulation" CR
20 0 DO
  19 I - 0 DO
    18 J - 0 DO
      17 K - 0 DO
        \ Simulate deep computation
        I J K + + DROP
      LOOP
    LOOP
  LOOP
LOOP
." Deep recursion simulation completed" CR

\ Test 12: Rapid context switching
." Test 12: Rapid control context switching" CR
5000 0 DO
  I 4 MOD IF
    I 6 MOD IF
      I 8 MOD IF
        I 10 MOD IF THEN
      ELSE
        I 12 MOD IF THEN
      THEN
    ELSE
      I 14 MOD IF THEN
    THEN
  ELSE
    I 16 MOD IF THEN
  THEN
LOOP
." Rapid context switching completed" CR

\ Test 13: Maximum throughput test
." Test 13: Maximum throughput test" CR
1000000 0 DO LOOP
." 1M iteration maximum throughput completed" CR

\ Test 14: Memory consistency under load
." Test 14: Memory consistency under performance load" CR
DEPTH ." Stack depth before load test: " . CR
1000 0 DO
  I 
  I 2 MOD IF
    100 0 DO I J + LOOP
    DROP
  THEN
  DROP
LOOP
DEPTH ." Stack depth after load test: " . CR

." === Performance Stress Test Complete ===" CR