\ Edge cases and stress test suite
\ Tests boundary conditions and error handling

\ Test 1: Stack overflow protection
\ Note: Push many values to test stack limits
\ 100 0 DO I LOOP \ Push 100 values
\ DEPTH . CR

\ Test 2: Deep nesting of control structures
1 IF 
  1 IF 
    1 IF 
      1 IF 
        1 IF 
          99 
        THEN 
      THEN 
    THEN 
  THEN 
THEN
. CR

\ Test 3: Complex nested loops
3 0 DO
  3 0 DO
    3 0 DO
      I J + . 
    LOOP
    100 .
  LOOP
  200 .
LOOP
CR

\ Test 4: Large number arithmetic
32767 32767 + . CR \ Test 16-bit overflow
-32768 1 - . CR     \ Test underflow

\ Test 5: Division edge cases
1 1 / . CR    \ Should print 1
10 3 / . CR   \ Should print 3 (integer division)
10 3 MOD . CR \ Should print 1

\ Test 6: Zero operations
0 DUP . . CR     \ Should print "0 0"
0 0 + . CR       \ Should print 0  
0 5 * . CR       \ Should print 0
5 0 * . CR       \ Should print 0

\ Test 7: Negative number handling
-1 -1 + . CR     \ Should print -2
-5 ABS . CR      \ Should print 5
5 NEGATE NEGATE . CR \ Should print 5

\ Test 8: Comparison edge cases
-1 0 > . CR      \ Should print 0 (false)
0 -1 > . CR      \ Should print -1 (true)
-5 -3 > . CR     \ Should print 0 (false)
-3 -5 > . CR     \ Should print -1 (true)

\ Test 9: Loop edge cases
\ Empty range loops
5 5 DO I . LOOP  \ Should not execute
888 . CR         \ Should print 888

0 0 DO I . LOOP  \ Should not execute  
999 . CR         \ Should print 999

\ Test 10: Maximum loop iterations
\ 1000 0 DO LOOP  \ Stress test - empty loop body
777 . CR         \ Should print 777

\ Test 11: Bitwise operations on edge values
-1 -1 AND . CR   \ Should print -1
0 -1 OR . CR     \ Should print -1  
-1 -1 XOR . CR   \ Should print 0

\ Test 12: Character output edge cases
0 EMIT           \ NULL character
32 EMIT          \ Space
127 EMIT         \ DEL character
CR

\ Test 13: Stack manipulation edge cases
1 2 3
ROT ROT ROT . . . CR \ Triple rotation should restore order

\ Test 14: Control flow with calculations
10 5 - 3 > IF 111 ELSE 222 THEN . CR \ Should print 111

\ Test 15: Memory stress (within limits)
100 0 DO 
  I 
  I 1 + 
  + 
  DROP 
LOOP
555 . CR \ Should print 555

DEPTH . CR \ Should print 0 if balanced