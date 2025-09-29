\ Simple stress test for rForth control structures without complex printing

\ Test 1: Deep IF nesting (16 levels)
1 IF 
  1 IF 
    1 IF 
      1 IF 
        1 IF 
          1 IF 
            1 IF 
              1 IF 
                1 IF 
                  1 IF 
                    1 IF 
                      1 IF 
                        1 IF 
                          1 IF 
                            1 IF 
                              1 IF 
                                9999 .
                              THEN 
                            THEN 
                          THEN 
                        THEN 
                      THEN 
                    THEN 
                  THEN 
                THEN 
              THEN 
            THEN 
          THEN 
        THEN 
      THEN 
    THEN 
  THEN 
THEN

\ Test 2: Quadruple-nested loops with all indices (I, J, K, L)
3 0 DO
  3 0 DO  
    3 0 DO
      2 0 DO
        L . K . J . I .
      LOOP
    LOOP
  LOOP
LOOP

\ Test 3: Mixed IF/ELSE nesting
1 IF 
  0 IF 
    8888 . 
  ELSE 
    1 IF 
      0 IF 
        7777 .
      ELSE 
        1 IF 
          1 IF 
            6666 .
          THEN 
        THEN 
      THEN 
    THEN 
  THEN 
THEN

\ Test 4: IF inside nested loops
3 0 DO
  3 0 DO
    I J + 3 = IF
      I . J .
    THEN
  LOOP
LOOP

\ Test 5: Loops inside nested IF
1 IF
  1 IF
    1 IF
      5 0 DO
        3 0 DO
          I J + .
        LOOP
      LOOP
    THEN
  THEN
THEN

\ Test 6: Empty control structures
1 IF THEN
0 IF THEN  
5 0 DO LOOP
5 5 DO LOOP

\ Test 7: Single iteration
1 0 DO I . LOOP

\ Test 8: Zero iteration (equal bounds)
5 5 DO I . LOOP
999 .

\ Test 9: Performance test - large iteration count
10000 0 DO LOOP
777 .

\ Test 10: Stack operations in nested loops
0
4 1 DO
  3 1 DO
    2 1 DO
      I J * K + +
    LOOP
  LOOP
LOOP
.

\ Test 11: Complex branching patterns
10 0 DO
  I 2 MOD IF
    I 3 MOD IF
      111 .
    ELSE
      222 .
    THEN
  ELSE
    333 .
  THEN
LOOP

\ Test 12: LEAVE stress test
10 0 DO
  5 0 DO
    I J + 7 = IF LEAVE THEN
    I . J .
  LOOP
LOOP

\ Final stack depth check
DEPTH .