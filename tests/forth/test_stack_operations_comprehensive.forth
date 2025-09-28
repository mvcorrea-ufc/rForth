\ Comprehensive stack operations test suite
\ Tests all stack manipulation words

\ Setup test values
10 20 30 40 50

\ Test 1: DEPTH
DEPTH . \ Should print 5
CR

\ Test 2: DUP
DUP . . \ Should print 50 50
CR

\ Test 3: DROP  
DROP

\ Test 4: SWAP
SWAP . . \ Should print 30 40
CR

\ Test 5: ROT
10 20 30
ROT . . . \ Should print 10 30 20
CR

\ Test 6: OVER
100 200
OVER . . . \ Should print 100 200 100
CR

\ Test 7: Stack state check
DEPTH . \ Should show current depth
CR

\ Test 8: Clear and rebuild
CLEAR
1 2 3 4 5
DEPTH . \ Should print 5

\ Test 9: Multiple operations
DUP SWAP ROT . . . \ Complex manipulation
CR

\ Test 10: Stack underflow protection test
\ Note: These should generate errors in robust implementation
\ CLEAR
\ DROP \ Should error - stack underflow

\ Test 11: Deep stack test
CLEAR
10 0 DO I LOOP \ Push 0-9 onto stack
DEPTH . \ Should print 10
CR

\ Clean up - print and clear remaining stack
: PRINT_STACK 
  DEPTH DUP . 
  0 DO . LOOP ;

\ Note: This uses colon definitions which aren't implemented yet
\ For now, just clear manually:
CLEAR
DEPTH . \ Should print 0
CR