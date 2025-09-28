\ Test new arithmetic words
\ Test /MOD operation
17 5 /MOD . .  \ Should print: 3 2 (quotient, remainder)
CR

\ Test 1+ operation  
41 1+ .           \ Should print: 42
CR

\ Test 1- operation
43 1- .           \ Should print: 42  
CR

\ Test 2* operation
21 2* .           \ Should print: 42
CR

\ Test 2/ operation
84 2/ .           \ Should print: 42
CR

\ Test combined operations
5 1+ 2* 1- .      \ Should print: 11 (5+1=6, 6*2=12, 12-1=11)
CR

DEPTH . \ Should be 0
CR