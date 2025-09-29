\ Performance limits testing

\ Test 1: Large single loop
1000 0 DO LOOP
111 .

\ Test 2: Medium nested loops  
100 0 DO
  10 0 DO LOOP
LOOP
222 .

\ Test 3: Smaller nested with more levels
10 0 DO
  10 0 DO
    5 0 DO LOOP
  LOOP
LOOP
333 .

\ Test 4: Deep IF nesting performance
1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF
  444 .
THEN THEN THEN THEN THEN THEN THEN THEN

\ Test 5: Mixed control structures  
50 0 DO
  I 2 MOD IF
    I 5 MOD IF
      555 .
    THEN
  THEN
LOOP

\ Final marker
999 .