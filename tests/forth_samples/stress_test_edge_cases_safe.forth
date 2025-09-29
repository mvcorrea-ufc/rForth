\ Safe edge cases testing

\ Test 1: Zero iteration loops
5 5 DO I . LOOP
888 .

\ Test 2: Single iteration
1 0 DO I . LOOP

\ Test 3: Empty control structures
1 IF THEN
0 IF THEN

\ Test 4: Minimal nesting 
2 0 DO
  2 0 DO
    I J + .
  LOOP
LOOP

\ Test 5: LEAVE functionality
10 0 DO
  I 5 = IF LEAVE THEN
  I .
LOOP

\ Test 6: Stack operations
DEPTH .
42 
DEPTH .
DROP
DEPTH .

\ Final marker
999 .