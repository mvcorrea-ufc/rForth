\ =============================================================================
\ Basic Arithmetic Operations - Beginner Level (Simple Version)
\ =============================================================================
\ This demonstrates basic Forth arithmetic without string output
\ 
\ HOW TO RUN: cargo run --bin rforth -- examples/beginner/01_basic_arithmetic_simple.forth
\ =============================================================================

\ Basic addition: 5 + 3 = 8
5 3 +
. CR

\ Basic multiplication: 7 * 6 = 42  
7 6 *
. CR

\ Using DUP to square a number: 9 * 9 = 81
9 DUP *
. CR

\ Multiple operations: (10 + 5) * 2 = 30
10 5 + 2 *
. CR

\ Order matters for subtraction: 20 - 8 = 12
20 8 -
. CR

\ And for division: 100 / 4 = 25
100 4 /
. CR

\ Chain multiple operations: 2 * 3 + 4 * 5 = 26
2 3 * 4 5 * +
. CR

\ Test complete - all results should be printed above