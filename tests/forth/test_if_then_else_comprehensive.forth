\ Comprehensive IF/THEN/ELSE test suite
\ Tests all conditional execution scenarios

\ Test 1: Simple IF true
1 IF 42 THEN
.
CR

\ Test 2: Simple IF false (should not execute)
0 IF 99 THEN

\ Test 3: IF-ELSE true branch
1 IF 100 ELSE 200 THEN
.
CR

\ Test 4: IF-ELSE false branch  
0 IF 300 ELSE 400 THEN
.
CR

\ Test 5: Nested IF (both true)
1 IF 1 IF 500 THEN THEN
.
CR

\ Test 6: Nested IF (outer false, should skip all)
0 IF 1 IF 600 THEN THEN

\ Test 7: Nested IF-ELSE combinations
1 IF 
  1 IF 
    700 
  ELSE 
    800 
  THEN 
ELSE 
  900 
THEN
.
CR

\ Test 8: Complex nested structure
1 IF 
  0 IF 
    1000 
  ELSE 
    1100 
  THEN 
  1200 
THEN
. .
CR

\ Test 9: Triple nested (all conditions true)
1 IF 
  1 IF 
    1 IF 
      1300 
    THEN 
  THEN 
THEN
.
CR

\ Test 10: Triple nested with middle false
1 IF 
  0 IF 
    1 IF 
      1400 
    THEN 
  ELSE
    1500
  THEN 
THEN
.
CR

\ Expected output:
\ 42
\ 100
\ 400
\ 500
\ 1200 1100
\ 1300
\ 1500

DEPTH . \ Should be 0
CR