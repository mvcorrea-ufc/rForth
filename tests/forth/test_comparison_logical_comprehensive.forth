\ Comprehensive comparison and logical operations test suite
\ Tests all comparison and bitwise operations

\ Test 1: Equality (true)
5 5 = . \ Should print -1 (true)
CR

\ Test 2: Equality (false)  
5 3 = . \ Should print 0 (false)
CR

\ Test 3: Not equal (true)
5 3 <> . \ Should print -1 (true)
CR

\ Test 4: Not equal (false)
5 5 <> . \ Should print 0 (false)
CR

\ Test 5: Less than (true)
3 5 < . \ Should print -1 (true)
CR

\ Test 6: Less than (false)
5 3 < . \ Should print 0 (false)
CR

\ Test 7: Greater than (true)
5 3 > . \ Should print -1 (true)
CR

\ Test 8: Greater than (false)
3 5 > . \ Should print 0 (false)
CR

\ Test 9: Less than or equal (true)
3 5 <= . \ Should print -1 (true)
3 3 <= . \ Should print -1 (true)
CR

\ Test 10: Greater than or equal (true)
5 3 >= . \ Should print -1 (true)
5 5 >= . \ Should print -1 (true)
CR

\ Test 11: Zero comparisons
0 0= . \ Should print -1 (true)
5 0= . \ Should print 0 (false)
CR

\ Test 12: Non-zero test
5 0<> . \ Should print -1 (true)
0 0<> . \ Should print 0 (false)
CR

\ Test 13: Negative test
-5 0< . \ Should print -1 (true)
5 0< . \ Should print 0 (false)
CR

\ Test 14: Positive test
5 0> . \ Should print -1 (true)
-5 0> . \ Should print 0 (false)
0 0> . \ Should print 0 (false)
CR

\ Test 15: Bitwise AND
12 10 AND . \ Should print 8 (1100 & 1010 = 1000)
CR

\ Test 16: Bitwise OR
12 10 OR . \ Should print 14 (1100 | 1010 = 1110)
CR

\ Test 17: Bitwise XOR
12 10 XOR . \ Should print 6 (1100 ^ 1010 = 0110)
CR

\ Test 18: Bitwise NOT
5 INVERT . \ Should print -6 (bitwise inversion)
CR

\ Test 19: Left shift
5 2 LSHIFT . \ Should print 20 (101 << 2 = 10100)
CR

\ Test 20: Right shift
20 2 RSHIFT . \ Should print 5 (10100 >> 2 = 101)
CR

\ Test 21: Comparison in conditionals
5 3 > IF 100 ELSE 200 THEN . \ Should print 100
CR

\ Test 22: Complex logical expression
\ Test: (5 > 3) AND (2 < 4)
5 3 > 2 4 < AND . \ Should print -1 (true)
CR

DEPTH . \ Should print 0
CR