\ Comprehensive stress test for deeply nested control structures
\ This test pushes rForth to its architectural limits

CR

\ Test 1: Maximum IF nesting depth (testing compilation limits)
." Test 1: Deep IF nesting (16 levels)" CR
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
                                9999 . ." <-- Deep IF result" CR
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

\ Test 2: Mixed nested IF/ELSE at maximum depth
." Test 2: Mixed IF/ELSE nesting" CR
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
            6666 . ." <-- Mixed IF/ELSE result" CR
          THEN 
        THEN 
      THEN 
    THEN 
  THEN 
THEN

\ Test 3: Maximum DO/LOOP nesting (4 levels using I, J, K, L)
." Test 3: Quadruple-nested loops with all indices" CR
3 0 DO
  3 0 DO  
    3 0 DO
      2 0 DO
        L . K . J . I . ." | " 
      LOOP
    LOOP
    CR
  LOOP
  ." Outer loop " I . CR
LOOP

\ Test 4: Loop nesting stress with calculations
." Test 4: Nested loops with stack operations" CR
0 \ Accumulator
4 1 DO
  3 1 DO
    2 1 DO
      I J * K + +
    LOOP
  LOOP
LOOP
." Final accumulator: " . CR

\ Test 5: IF inside deeply nested loops
." Test 5: Control flow inside nested loops" CR
3 0 DO
  3 0 DO
    I J + 3 = IF
      ." Found sum=3 at I=" I . ." J=" J . CR
    THEN
  LOOP
LOOP

\ Test 6: Loops inside deeply nested IF
." Test 6: Loops inside nested IF structures" CR
1 IF
  1 IF
    1 IF
      5 0 DO
        3 0 DO
          I J + .
        LOOP
        CR
      LOOP
    THEN
  THEN
THEN

\ Test 7: Asymmetric nesting patterns
." Test 7: Asymmetric control structure nesting" CR
1 IF
  4 0 DO
    I 2 = IF
      3 0 DO
        J .
      LOOP
    ELSE
      I .
    THEN
  LOOP
THEN
CR

\ Test 8: Maximum control stack stress
." Test 8: Control stack stress test" CR
1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF 1 IF
  5 0 DO 3 0 DO I J + . LOOP LOOP
THEN THEN THEN THEN THEN THEN THEN THEN
CR

." === Deep Nesting Stress Test Complete ===" CR