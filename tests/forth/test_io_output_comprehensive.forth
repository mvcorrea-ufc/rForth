\ Comprehensive I/O and output test suite
\ Tests all output and formatting operations

\ Test 1: Basic number output
42 . \ Should print "42 "
CR

\ Test 2: Multiple number output
1 2 3 . . . \ Should print "3 2 1 "
CR

\ Test 3: Character output with EMIT
65 EMIT \ Should print "A"
66 EMIT \ Should print "B"
67 EMIT \ Should print "C"
CR

\ Test 4: Space output
42 . SPACE 84 . \ Should print "42  84 "
CR

\ Test 5: Multiple spaces
5 SPACES 99 . \ Should print "     99 "
CR

\ Test 6: Carriage return
111 . CR 222 . \ Should print "111 " then newline then "222 "
CR

\ Test 7: Mixed output
100 . 65 EMIT SPACE 200 . CR \ Should print "100 A 200 " then newline
CR

\ Test 8: Large numbers
123456 . CR
-789012 . CR

\ Test 9: Zero and negative
0 . CR
-1 . CR
-999 . CR

\ Test 10: Output formatting test
\ Print numbers 0-9 with spaces
10 0 DO I . SPACE LOOP CR

\ Test 11: Tabular output simulation
\ Print a simple table
5 0 DO 
  5 0 DO 
    I J + . SPACE 
  LOOP 
  CR 
LOOP

\ Test 12: Character range test
\ Print A-Z (ASCII 65-90)
91 65 DO I EMIT LOOP CR

\ Test 13: Output with calculations
\ Print squares of 1-5
6 1 DO I DUP * . SPACE LOOP CR

\ Test 14: Stack depth display
1 2 3 4 5
DEPTH . CR \ Should show 5
. . . . . \ Clear stack by printing

\ Test 15: System information
WORDS \ List all available words

DEPTH . \ Should print 0
CR