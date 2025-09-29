\ Minimal stress test to isolate control flow issues

\ Test 1: Simple IF nesting (2 levels only)
1 IF 
  1 IF 
    100 .
  THEN 
THEN

\ Test 2: Simple loop nesting (2 levels only)
2 0 DO
  2 0 DO  
    I J + .
  LOOP
LOOP

\ Test 3: Test if the issue is with 4-level nesting
\ Let's try 3 levels first
2 0 DO
  2 0 DO  
    2 0 DO
      I J K + + .
    LOOP
  LOOP
LOOP

\ Test 4: Now try 4 levels with smaller bounds
2 0 DO
  2 0 DO  
    2 0 DO
      2 0 DO
        999 .
      LOOP
    LOOP
  LOOP
LOOP

\ Final marker
777 .