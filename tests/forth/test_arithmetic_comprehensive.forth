\ Comprehensive arithmetic operations test suite
\ Tests all mathematical primitives

\ Test 1: Basic addition
5 3 + . \ Should print 8
CR

\ Test 2: Basic subtraction  
10 3 - . \ Should print 7
CR

\ Test 3: Basic multiplication
4 6 * . \ Should print 24
CR

\ Test 4: Basic division
15 3 / . \ Should print 5
CR

\ Test 5: Modulo operation
17 5 MOD . \ Should print 2
CR

\ Test 6: Negation
42 NEGATE . \ Should print -42
CR

\ Test 7: Absolute value (positive)
-25 ABS . \ Should print 25
CR

\ Test 8: Absolute value (negative)
25 ABS . \ Should print 25
CR

\ Test 9: Minimum
10 5 MIN . \ Should print 5
CR

\ Test 10: Maximum
10 5 MAX . \ Should print 10
CR

\ Test 11: Complex expression: (5 + 3) * 2 - 1
5 3 + 2 * 1 - . \ Should print 15
CR

\ Test 12: Division with remainder
22 7 / . \ Should print 3
22 7 MOD . \ Should print 1
CR

\ Test 13: Zero handling
0 5 + . \ Should print 5
0 5 * . \ Should print 0
CR

\ Test 14: Negative number arithmetic
-5 3 + . \ Should print -2
-5 -3 + . \ Should print -8
CR

\ Test 15: Order of operations test
\ Forth uses postfix, so: 2 3 + 4 * = (2+3)*4 = 20
2 3 + 4 * . \ Should print 20
CR

\ Test 16: Nested calculations
10 5 - 3 2 + * . \ Should print 25 ((10-5)*(3+2))
CR

\ Test 17: Division by zero protection
\ Note: Should generate error in robust implementation
\ 5 0 / \ Should error

DEPTH . \ Should print 0 if all values consumed
CR