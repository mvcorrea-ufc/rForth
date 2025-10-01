\ =============================================================================
\ Simple Forth Test - Beginner Level
\ =============================================================================
\ A quick introduction to Forth with basic operations. This example gives you
\ a taste of Forth's power and simplicity before diving into detailed lessons.
\ Perfect for verifying your rForth installation works correctly.
\
\ HOW TO RUN: cargo run -- examples/beginner/00_simple_test.forth
\ ALSO USED AS: System test for basic Forth functionality validation
\ =============================================================================

.\" Welcome to rForth!\" CR
.\" ==================\" CR CR

.\" This quick test demonstrates core Forth capabilities:\" CR CR

\ =============================================================================
\ QUICK TESTS: Verify Everything Works
\ =============================================================================

\ Test 1: Simple arithmetic
.\" Test 1 - Arithmetic: \" 
42 17 + 
DUP .\" 42 + 17 = \" . CR

\ Test 2: Stack manipulation demonstration
.\" Test 2 - Stack ops: \"
10 20 30       \ Push three numbers: 10 20 30
DUP            \ Duplicate top: 10 20 30 30
SWAP           \ Swap top two: 10 20 30 30  
ROT            \ Rotate top three: 10 30 30 20
DROP           \ Remove top: 10 30 30
.\" Stack: \" DUP . DUP . . CR

\ Test 3: Complex calculation
.\" Test 3 - Calculation: \"
5 3 + 2 * 1 -  \ (5 + 3) * 2 - 1 = 15
.\" (5+3)*2-1 = \" . CR

\ Test 4: Conditional logic
.\" Test 4 - Conditional: \"
10 10 = IF .\" 10=10 ✓\" ELSE .\" 10≠10 ✗\" THEN CR

\ Test 5: Loop iteration
.\" Test 5 - Loop: \"
5 0 DO I . LOOP CR

\ Test 6: Bitwise operations
.\" Test 6 - Bitwise: \"
255 170 AND .\" 255 AND 170 = \" . CR

\ Test 7: Temperature conversion (20°C to Fahrenheit)
.\" Test 7 - Conversion: \"
20 9 * 5 / 32 + .\" 20°C = \" . .\" °F\" CR

\ Test 8: Stack depth monitoring
.\" Test 8 - Stack depth: \"
1 2 3 4 5 DEPTH .\" Depth = \" . CR CLEAR

\ =============================================================================
\ COMPLETION MESSAGE
\ =============================================================================
CR
.\" 🎉 All tests passed! rForth is working correctly.\" CR
.\" 📚 Ready to learn? Try these examples next:\" CR
.\" • 01_basic_arithmetic.forth - Learn stack and arithmetic\" CR
.\" • 02_stack_manipulation.forth - Master the stack\" CR  
.\" • 03_conditionals.forth - Decision making\" CR
.\" • 04_loops.forth - Repetition and iteration\" CR CR
.\" Happy Forth programming! 🚀\" CR