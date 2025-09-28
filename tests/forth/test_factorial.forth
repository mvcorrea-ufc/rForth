\ Factorial recursive algorithm implementation

\ Define factorial recursively
\ FACTORIAL ( n -- n! )
\ If n <= 1, return 1, otherwise return n * (n-1)!
: FACTORIAL 
  DUP 1 <= IF 
    DROP 1 
  ELSE 
    DUP 1 - FACTORIAL * 
  THEN ;

\ Test cases for factorial
0 FACTORIAL . CR  \ Should print: 1
1 FACTORIAL . CR  \ Should print: 1  
2 FACTORIAL . CR  \ Should print: 2
3 FACTORIAL . CR  \ Should print: 6
4 FACTORIAL . CR  \ Should print: 24
5 FACTORIAL . CR  \ Should print: 120

\ More comprehensive test
6 FACTORIAL . CR  \ Should print: 720

\ Edge case testing
10 DUP . CR FACTORIAL . CR  \ 10! = 3628800

\ Clean up stack
DEPTH . CR