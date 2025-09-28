\ Test Forth program demonstrating basic functionality
\ This file can be run with: cargo run -- examples/test.forth

\ Basic arithmetic test
42 17 +
DUP .          \ Print the result (59)
CR             \ New line

\ Stack manipulation test  
10 20 30       \ Push three numbers
DUP            \ Duplicate top: 10 20 30 30
SWAP           \ Swap top two: 10 20 30 30
ROT            \ Rotate top three: 10 30 30 20
DROP           \ Remove top: 10 30 30

\ Print stack contents
." Stack contains: "
DUP . DUP . .  \ Print all three numbers
CR

\ Arithmetic sequence: (5 + 3) * 2 - 1
5 3 + 2 * 1 -
." Calculation result: " . CR

\ Comparison test
10 10 =
IF
    ." Ten equals ten - correct!" CR
THEN

\ Logical operations
0xFF 0xAA AND
." Bitwise AND result: " . CR

\ Temperature conversion: 20°C to Fahrenheit
\ Formula: F = C * 9 / 5 + 32
20 9 * 5 / 32 +
." 20°C in Fahrenheit: " . CR

\ Stack depth test
1 2 3 4 5
DEPTH
." Stack depth: " . CR
CLEAR

." Test program completed successfully!" CR