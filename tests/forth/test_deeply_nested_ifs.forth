\ Test deeply nested IF structures - the critical test case that exposed stack underflow
\ This test validates the compilation-based control flow architecture

\ Test 1: Simple nested IF (2 levels)
1 IF 
  1 IF 
    100 . 
  THEN 
THEN 
CR

\ Test 2: Nested IF-ELSE (2 levels, true path)
1 IF 
  1 IF 
    200 . 
  ELSE 
    300 . 
  THEN 
ELSE 
  400 . 
THEN 
CR

\ Test 3: Nested IF-ELSE (2 levels, false inner)
1 IF 
  0 IF 
    500 . 
  ELSE 
    600 . 
  THEN 
ELSE 
  700 . 
THEN 
CR

\ Test 4: Triple nested (3 levels)
1 IF 
  1 IF 
    1 IF 
      800 . 
    THEN 
  THEN 
THEN 
CR

\ Test 5: Triple nested with ELSE
1 IF 
  0 IF 
    900 . 
  ELSE 
    1 IF 
      1000 . 
    ELSE 
      1100 . 
    THEN 
  THEN 
ELSE 
  1200 . 
THEN 
CR

\ Test 6: Complex asymmetric nesting
1 IF 
  1 IF 
    0 IF 
      1300 . 
    ELSE 
      1 IF 
        1400 . 
      THEN 
    THEN 
  ELSE 
    1500 . 
  THEN 
  1600 . 
THEN 
CR

\ Test 7: Mixed true/false conditions in deep nesting
0 IF 
  1700 . 
ELSE 
  1 IF 
    0 IF 
      1800 . 
    ELSE 
      1 IF 
        1900 . 
      ELSE 
        2000 . 
      THEN 
    THEN 
  THEN 
THEN 
CR

\ Test 8: Four levels deep (stress test)
1 IF 
  1 IF 
    1 IF 
      1 IF 
        2100 . 
      THEN 
    THEN 
  THEN 
THEN 
CR