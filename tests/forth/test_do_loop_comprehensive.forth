\ Comprehensive DO/LOOP test suite
\ Tests all loop variations and edge cases

\ Test 1: Basic DO/LOOP counting 0 to 2
3 0 DO I . LOOP
CR

\ Test 2: DO/LOOP counting 1 to 4  
5 1 DO I . LOOP
CR

\ Test 3: ?DO with equal limits (should skip)
5 5 ?DO I . LOOP
999 . \ Should print 999
CR

\ Test 4: ?DO with different limits (should execute)
3 0 ?DO I . LOOP
CR

\ Test 5: +LOOP with increment of 2
10 0 DO I . 2 +LOOP
CR

\ Test 6: +LOOP with increment of 3
12 3 DO I . 3 +LOOP
CR

\ Test 7: +LOOP with negative increment (countdown)
0 10 DO I . -2 +LOOP
CR

\ Test 8: LEAVE for early exit
10 0 DO I . I 3 = IF LEAVE THEN LOOP
CR

\ Test 9: Empty loop body
5 0 DO LOOP
888 . \ Should print 888
CR

\ Test 10: Loop with calculations
0 \ Accumulator
5 1 DO I + LOOP
. \ Should print 15 (1+2+3+4+5)
CR

\ Test 11: Nested loops with I and J
3 0 DO
  2 0 DO
    J . I . 
  LOOP
  100 . \ Separator
LOOP
CR

\ Test 12: Nested loops with different ranges
4 1 DO
  3 0 DO
    J . I . 
  LOOP
  200 . \ Separator  
LOOP
CR

\ Expected output pattern:
\ 0 1 2
\ 1 2 3 4
\ 999
\ 0 1 2  
\ 0 2 4 6 8
\ 3 6 9
\ 10 8 6 4 2
\ 0 1 2 3
\ 888
\ 15
\ 0 0 0 1 100 1 0 1 1 100 2 0 2 1 100
\ 1 0 1 1 1 2 200 2 0 2 1 2 2 200 3 0 3 1 3 2 200

DEPTH . \ Should be 0
CR