\ =============================================================================
\ Stack Manipulation - Beginner Level
\ =============================================================================
\ Master the stack! Understanding stack manipulation is the key to becoming
\ proficient in Forth. The stack is your workspace - learn to use it well!
\
\ HOW TO RUN: cargo run -- examples/beginner/02_stack_manipulation.forth
\ =============================================================================

." Welcome to Stack Manipulation!" CR CR

\ =============================================================================
\ LESSON 1: Understanding the Stack
\ =============================================================================
." LESSON 1: Visualizing the Stack" CR
." ------------------------------" CR

." The stack grows upward. Let's build one step by step:" CR

10 
." After '10': stack has [10]" CR

20
." After '20': stack has [10, 20] (20 is on top)" CR  

30
." After '30': stack has [10, 20, 30] (30 is on top)" CR

\ Let's see what's on top without removing it
DUP . ." <- This is the top of stack (30)" CR

DROP DROP DROP  \ Clean up for next lesson
CR

\ =============================================================================
\ LESSON 2: Basic Stack Words
\ =============================================================================
." LESSON 2: Essential Stack Words" CR
." ------------------------------" CR

\ DUP - Duplicate the top item
100 DUP
." After '100 DUP': " DUP . ." and " . ." (both 100)" CR

\ SWAP - Exchange the top two items  
5 7 SWAP
." After '5 7 SWAP': " . ." then " . ." (7 then 5)" CR

\ DROP - Remove the top item
42 99 DROP
." After '42 99 DROP': " . ." (only 42 remains)" CR

CR

\ =============================================================================
\ LESSON 3: Advanced Stack Operations
\ =============================================================================
." LESSON 3: Advanced Stack Operations" CR
." ---------------------------------" CR

\ ROT - Rotate the top three items (third becomes first)
1 2 3 ROT
." After '1 2 3 ROT': " . ." " . ." " . ." (2 3 1)" CR

\ OVER - Copy the second item to the top
10 20 OVER  
." After '10 20 OVER': " . ." " . ." " . ." (20 10 20)" CR

CR

\ =============================================================================
\ LESSON 4: Stack Depth and Clearing
\ =============================================================================
." LESSON 4: Managing Stack Depth" CR
." -----------------------------" CR

\ Put several items on the stack
1 2 3 4 5

\ Check how many items we have
DEPTH ." Stack depth: " . CR

\ Clear everything
CLEAR

DEPTH ." Stack depth after CLEAR: " . CR
CR

\ =============================================================================
\ LESSON 5: Practical Stack Manipulation
\ =============================================================================
." LESSON 5: Practical Examples" CR
." ---------------------------" CR

\ Example 1: Calculate average of three numbers (2, 4, 6)
." Calculating average of 2, 4, 6:" CR
2 4 6           \ Put the three numbers on stack
+ +             \ Add them all: 2+4+6 = 12  
3 /             \ Divide by count: 12/3 = 4
." Average: " . CR

\ Example 2: Swap numerator and denominator, then divide
." Calculating 15/3 by first putting 3 15, then swapping:" CR
3 15 SWAP /     \ Put divisor first, then dividend, swap, divide
." 15/3 = " . CR

\ Example 3: Use DUP to calculate x² + x where x = 7
." Calculating x² + x where x = 7:" CR
7 DUP DUP * +   \ 7, duplicate to get 7 7, duplicate again for 7 7 7, 
                \ multiply to get 7 49, add to get 56
." 7² + 7 = " . CR

CR

\ =============================================================================
\ LESSON 6: Stack Visualization Challenge
\ =============================================================================
." LESSON 6: Challenge - Predict the Result!" CR
." ----------------------------------------" CR

." Can you predict what this sequence will produce?" CR
." Sequence: 5 3 DUP + SWAP -" CR
." " CR

\ Let's trace through it:
\ 5        -> [5]
\ 5 3      -> [5, 3] 
\ 5 3 DUP  -> [5, 3, 3]
\ 5 3 3 +  -> [5, 6]     (3+3=6)
\ 5 6 SWAP -> [6, 5]     (swap top two)
\ 6 5 -    -> [1]        (6-5=1)

5 3 DUP + SWAP -
." Result: " . CR
." (Answer: 1, because we calculated (3+3) - 5 = 6 - 5 = 1)" CR

CR

\ =============================================================================
\ LESSON 7: Stack Safety Tips
\ =============================================================================
." LESSON 7: Stack Safety" CR
." --------------------" CR

." Important reminders:" CR
." • Always know what's on your stack" CR
." • Use DEPTH to check stack size" CR  
." • Use CLEAR when you get confused" CR
." • Practice stack visualization" CR

\ Demonstrate stack underflow protection
." Trying to add with empty stack (should show error gracefully):" CR
CLEAR
\ Uncomment the next line to see error handling:
\ +

CR

\ =============================================================================
\ CONGRATULATIONS!
\ =============================================================================
." ============================================" CR
." 🎉 STACK MASTER! 🎉" CR
." You've mastered stack manipulation!" CR  
." ============================================" CR CR

." What you learned:" CR
." • DUP duplicates the top item" CR
." • SWAP exchanges top two items" CR
." • ROT rotates top three items" CR
." • OVER copies second to top" CR
." • DROP removes the top item" CR
." • DEPTH shows stack size" CR
." • CLEAR empties the stack" CR CR

." Next: Try 03_conditionals.forth" CR  
." to learn IF/THEN/ELSE!" CR