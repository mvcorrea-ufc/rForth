\ =============================================================================
\ Basic Arithmetic Operations - Beginner Level
\ =============================================================================
\ This is your first Forth program! It demonstrates the fundamental concepts
\ of stack-based arithmetic that make Forth unique and powerful.
\
\ HOW TO RUN: cargo run -- examples/beginner/01_basic_arithmetic.forth
\ =============================================================================

\ Forth uses a "stack" to store numbers. Think of it like a stack of plates:
\ - Numbers are "pushed" onto the top
\ - Operations "pop" numbers from the top
\ - Results are "pushed" back onto the top

." Welcome to Forth Arithmetic! " CR CR

\ =============================================================================
\ LESSON 1: Simple Addition
\ =============================================================================
." LESSON 1: Simple Addition" CR
." -----------------------" CR

\ Let's add 5 + 3:
5 3 +           \ Push 5, push 3, then add them
." 5 + 3 = " . CR   \ Print the result (8)

\ The stack after each step:
\ 5      -> stack: [5]
\ 5 3    -> stack: [5, 3]  
\ 5 3 +  -> stack: [8]     (5 and 3 are consumed, result 8 is pushed)

CR

\ =============================================================================
\ LESSON 2: Multiple Operations
\ =============================================================================
." LESSON 2: Multiple Operations" CR
." -----------------------------" CR

\ Let's calculate: (10 + 5) * 2
10 5 + 2 *      \ Add first, then multiply
." (10 + 5) * 2 = " . CR

\ The stack after each step:
\ 10         -> stack: [10]
\ 10 5       -> stack: [10, 5]
\ 10 5 +     -> stack: [15]
\ 15 2       -> stack: [15, 2] 
\ 15 2 *     -> stack: [30]

CR

\ =============================================================================
\ LESSON 3: Understanding Stack Order
\ =============================================================================
." LESSON 3: Understanding Stack Order" CR
." ----------------------------------" CR

\ In Forth, operations work on the TOP of the stack first
\ For subtraction and division, order matters!

8 3 -           \ This means: 8 - 3 = 5 (NOT 3 - 8)
." 8 - 3 = " . CR

12 4 /          \ This means: 12 / 4 = 3 (NOT 4 / 12)  
." 12 / 4 = " . CR

CR

\ =============================================================================
\ LESSON 4: The DUP Word (Duplicate)
\ =============================================================================
." LESSON 4: The DUP Word" CR
." --------------------" CR

\ DUP duplicates the top number on the stack
\ This is useful when you need the same number twice

5 DUP *         \ Square 5: duplicate it, then multiply (5 * 5)
." 5 squared = " . CR

\ The stack progression:
\ 5       -> stack: [5]
\ 5 DUP   -> stack: [5, 5]  (top number duplicated)
\ 5 5 *   -> stack: [25]    (5 * 5 = 25)

CR

\ =============================================================================
\ LESSON 5: Modulo (Remainder) Operation
\ =============================================================================
." LESSON 5: Modulo Operation" CR
." -------------------------" CR

17 5 MOD        \ Find remainder of 17 ÷ 5
." 17 MOD 5 = " . CR   \ Should print 2 (because 17 = 5*3 + 2)

CR

\ =============================================================================
\ LESSON 6: Your First Calculation Challenge!
\ =============================================================================
." LESSON 6: Calculation Challenge" CR
." ------------------------------" CR

\ Calculate the area of a circle with radius 5
\ Formula: Area = π * r²  (we'll use 314 for π*100 to avoid decimals)
\ So: Area = 314 * r² / 100

5 DUP * 314 * 100 /     \ r² * π * 100 / 100
." Area of circle (radius 5): " . CR

\ Breaking it down:
\ 5 DUP   -> [5, 5]      (radius and its duplicate)  
\ 5 5 *   -> [25]        (r² = radius squared)
\ 25 314  -> [25, 314]   (π approximation * 100)
\ 25 314 * -> [7850]     (r² * π * 100)
\ 7850 100 -> [7850, 100]
\ 7850 100 / -> [78]     (final area, approximately)

CR

\ =============================================================================
\ CONGRATULATIONS!
\ =============================================================================
." ============================================" CR
." 🎉 CONGRATULATIONS! 🎉" CR  
." You've completed Basic Arithmetic!" CR
." ============================================" CR CR

." What you learned:" CR
." • Numbers are pushed onto a stack" CR
." • Operations consume stack items" CR  
." • Results are pushed back" CR
." • DUP duplicates the top item" CR
." • Order matters for - and /" CR CR

." Next: Try 02_stack_manipulation.forth" CR
." to learn more stack operations!" CR