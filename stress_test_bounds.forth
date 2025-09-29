\ Test to find the practical bounds for loop nesting

\ Test 1: Progressive increase in loop bounds
3 0 DO
  3 0 DO  
    I J + .
  LOOP
LOOP

\ Test 2: Slightly larger bounds
5 0 DO
  3 0 DO  
    I J + .
  LOOP
LOOP

\ Test 3: Test 4-level nesting with small bounds
2 0 DO
  2 0 DO  
    2 0 DO
      2 0 DO
        L K J I + + + .
      LOOP
    LOOP
  LOOP
LOOP

\ Test 4: Test empty structures work
1 IF THEN
5 0 DO LOOP

\ Final marker to confirm completion
888 .