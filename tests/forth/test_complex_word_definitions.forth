\ Test complex word definitions with control structures

\ Define ABS word that calculates absolute value  
: ABS DUP 0< IF NEGATE THEN ;

\ Test positive number
5 ABS . CR      \ Should print: 5

\ Test negative number  
-7 ABS . CR     \ Should print: 7

\ Define a word that uses loops
: SUM-TO-N 0 SWAP 1+ 1 DO I + LOOP ;

\ Test sum from 1 to 5: 1+2+3+4+5 = 15
5 SUM-TO-N . CR

\ Test defining words that call other defined words
: SQUARE DUP * ;
: FOURTH SQUARE SQUARE ;

\ Test 2^4 = 16
2 FOURTH . CR

\ Check stack is clean
DEPTH . CR