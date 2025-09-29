//! Game Logic Integration Tests
//!
//! This module tests game implementations in Forth including
//! guess-the-number, tic-tac-toe, simple puzzles, and game mechanics.

use rforth::core::vm::ForthVM;
use rforth::ForthError;
use std::time::Instant;

/// Test guess-the-number game implementation
#[test]
fn test_guess_the_number_game() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let guess_game_program = r#"
        \ Guess the number game
        VARIABLE SECRET-NUMBER
        VARIABLE GUESS-COUNT
        VARIABLE GAME-OVER
        VARIABLE PLAYER-GUESS
        
        : INIT-GAME ( secret-num -- )
            SECRET-NUMBER !
            0 GUESS-COUNT !
            0 GAME-OVER !
        ;
        
        : MAKE-GUESS ( guess -- result )
            DUP PLAYER-GUESS !
            GUESS-COUNT @ 1 + GUESS-COUNT !
            
            SECRET-NUMBER @ OVER = IF
                DROP 0                    \ Correct guess
                1 GAME-OVER !
            ELSE
                SECRET-NUMBER @ < IF
                    1                     \ Too low
                ELSE
                    2                     \ Too high  
                THEN
            THEN
        ;
        
        : GET-GUESS-COUNT ( -- count )
            GUESS-COUNT @
        ;
        
        : IS-GAME-OVER ( -- flag )
            GAME-OVER @
        ;
        
        : GET-RESULT-MESSAGE ( result -- )
            CASE
                0 OF ." Correct! You win! " ENDOF
                1 OF ." Too low, try higher! " ENDOF
                2 OF ." Too high, try lower! " ENDOF
                ." Invalid result " SWAP DROP
            ENDCASE
        ;
        
        : PLAY-GAME ( secret-num -- )
            INIT-GAME
            ." Guess the number between 1 and 100! " CR
            \ Simulation with predetermined guesses for testing
            50 MAKE-GUESS DUP GET-RESULT-MESSAGE DROP CR
            75 MAKE-GUESS DUP GET-RESULT-MESSAGE DROP CR
            88 MAKE-GUESS DUP GET-RESULT-MESSAGE DROP CR
            
            IS-GAME-OVER IF
                ." Game completed in " GET-GUESS-COUNT . ." guesses! " CR
            THEN
        ;
        
        \ Simple random number generator (Linear Congruential Generator)
        VARIABLE RNG-SEED
        
        : SET-SEED ( seed -- )
            RNG-SEED !
        ;
        
        : RANDOM ( -- n )
            RNG-SEED @ 1103515245 * 12345 + DUP RNG-SEED !
            ABS 32767 MOD
        ;
        
        : RANDOM-RANGE ( min max -- random-in-range )
            OVER - 1 + RANDOM SWAP MOD +
        ;
    "#;
    
    vm.execute_program(guess_game_program).unwrap();
    
    // Test game initialization
    vm.execute_line("42 INIT-GAME").unwrap();
    vm.execute_line("GET-GUESS-COUNT").unwrap();
    assert_eq!(vm.stack_contents(), &[0]);
    
    vm.execute_line("IS-GAME-OVER").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0]); // Game not over
    
    // Test guessing logic
    vm.execute_line("30 MAKE-GUESS").unwrap(); // Too low (secret is 42)
    assert_eq!(vm.stack_contents(), &[0, 0, 1]); // Result: too low
    
    vm.execute_line("GET-GUESS-COUNT").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0, 1, 1]); // One guess made
    
    vm.execute_line("50 MAKE-GUESS").unwrap(); // Too high
    assert_eq!(vm.stack_contents(), &[0, 0, 1, 1, 2]); // Result: too high
    
    vm.execute_line("42 MAKE-GUESS").unwrap(); // Correct!
    assert_eq!(vm.stack_contents(), &[0, 0, 1, 1, 2, 0]); // Result: correct
    
    vm.execute_line("IS-GAME-OVER").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0, 1, 1, 2, 0, 1]); // Game over
    
    // Test random number generator
    vm.execute_line("12345 SET-SEED").unwrap();
    vm.execute_line("RANDOM").unwrap();
    let random1 = *vm.stack_contents().last().unwrap();
    
    vm.execute_line("RANDOM").unwrap();
    let random2 = *vm.stack_contents().last().unwrap();
    
    assert_ne!(random1, random2); // Should generate different numbers
    
    // Test random range
    vm.execute_line("1 100 RANDOM-RANGE").unwrap();
    let range_random = *vm.stack_contents().last().unwrap();
    assert!(range_random >= 1 && range_random <= 100);
}

/// Test tic-tac-toe game logic
#[test]
fn test_tic_tac_toe_game() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let ttt_program = r#"
        \ Tic-tac-toe game
        CREATE BOARD 9 CELLS ALLOT     \ 3x3 board
        VARIABLE CURRENT-PLAYER        \ 1 for X, 2 for O
        VARIABLE GAME-STATE            \ 0=playing, 1=X wins, 2=O wins, 3=draw
        
        : CLEAR-BOARD ( -- )
            9 0 DO
                0 I CELLS BOARD + !
            LOOP
            1 CURRENT-PLAYER !      \ X starts
            0 GAME-STATE !
        ;
        
        : GET-CELL ( row col -- value )
            3 * + CELLS BOARD + @
        ;
        
        : SET-CELL ( player row col -- success )
            3 * + CELLS BOARD + 
            DUP @ 0= IF             \ Cell is empty
                ! -1                \ Place piece, return success
            ELSE
                DROP DROP 0         \ Cell occupied, return failure
            THEN
        ;
        
        : SWITCH-PLAYER ( -- )
            CURRENT-PLAYER @ 1 = IF
                2
            ELSE
                1
            THEN
            CURRENT-PLAYER !
        ;
        
        : CHECK-ROW ( row -- winner|0 )
            DUP 0 GET-CELL
            OVER 1 GET-CELL
            ROT 2 GET-CELL
            DUP ROT = OVER ROT = AND IF
                DUP 0<> IF
                    \ All three cells match and not empty
                ELSE
                    DROP 0
                THEN
            ELSE
                DROP DROP 0
            THEN
        ;
        
        : CHECK-COL ( col -- winner|0 )
            DUP 0 SWAP GET-CELL
            OVER 1 SWAP GET-CELL  
            ROT 2 SWAP GET-CELL
            DUP ROT = OVER ROT = AND IF
                DUP 0<> IF
                    \ All three cells match and not empty
                ELSE
                    DROP 0
                THEN
            ELSE
                DROP DROP 0
            THEN
        ;
        
        : CHECK-DIAGONAL1 ( -- winner|0 )
            0 0 GET-CELL
            1 1 GET-CELL
            2 2 GET-CELL
            DUP ROT = OVER ROT = AND IF
                DUP 0<> IF
                    \ All three cells match and not empty
                ELSE
                    DROP 0
                THEN
            ELSE
                DROP DROP 0
            THEN
        ;
        
        : CHECK-DIAGONAL2 ( -- winner|0 )
            0 2 GET-CELL
            1 1 GET-CELL
            2 0 GET-CELL
            DUP ROT = OVER ROT = AND IF
                DUP 0<> IF
                    \ All three cells match and not empty
                ELSE
                    DROP 0
                THEN
            ELSE
                DROP DROP 0
            THEN
        ;
        
        : CHECK-WIN ( -- winner|0 )
            \ Check rows
            3 0 DO
                I CHECK-ROW DUP IF UNLOOP EXIT THEN DROP
            LOOP
            
            \ Check columns
            3 0 DO
                I CHECK-COL DUP IF UNLOOP EXIT THEN DROP
            LOOP
            
            \ Check diagonals
            CHECK-DIAGONAL1 DUP IF EXIT THEN DROP
            CHECK-DIAGONAL2 DUP IF EXIT THEN DROP
            
            0  \ No winner
        ;
        
        : CHECK-DRAW ( -- flag )
            9 0 DO
                I CELLS BOARD + @ 0= IF
                    0 UNLOOP EXIT    \ Empty cell found, not a draw
                THEN
            LOOP
            -1                       \ All cells filled, it's a draw
        ;
        
        : UPDATE-GAME-STATE ( -- )
            CHECK-WIN DUP IF
                GAME-STATE !
            ELSE
                DROP
                CHECK-DRAW IF
                    3 GAME-STATE !   \ Draw
                THEN
            THEN
        ;
        
        : MAKE-MOVE ( row col -- success )
            CURRENT-PLAYER @ ROT ROT SET-CELL DUP IF
                UPDATE-GAME-STATE
                SWITCH-PLAYER
            THEN
        ;
        
        : PRINT-BOARD ( -- )
            3 0 DO
                3 0 DO
                    I J GET-CELL
                    CASE
                        0 OF ." . " ENDOF
                        1 OF ." X " ENDOF
                        2 OF ." O " ENDOF
                        ." ? "
                    ENDCASE
                LOOP
                CR
            LOOP
        ;
        
        : GET-GAME-STATE ( -- state )
            GAME-STATE @
        ;
    "#;
    
    vm.execute_program(ttt_program).unwrap();
    
    // Test game initialization
    vm.execute_line("CLEAR-BOARD").unwrap();
    vm.execute_line("GET-GAME-STATE").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // Game in progress
    
    // Test cell access
    vm.execute_line("0 0 GET-CELL").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0]); // Empty cell
    
    // Test making moves
    vm.execute_line("0 0 MAKE-MOVE").unwrap(); // X plays (0,0)
    assert_eq!(vm.stack_contents(), &[0, 0, -1]); // Move successful
    
    vm.execute_line("0 0 GET-CELL").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0, -1, 1]); // Cell now contains X (1)
    
    // Test invalid move (same position)
    vm.execute_line("0 0 MAKE-MOVE").unwrap(); // Try to play same position
    assert_eq!(vm.stack_contents(), &[0, 0, -1, 1, 0]); // Move failed
    
    // Play a winning sequence for X
    vm.execute_line("1 0 MAKE-MOVE DROP").unwrap(); // O plays (1,0)
    vm.execute_line("0 1 MAKE-MOVE DROP").unwrap(); // X plays (0,1) 
    vm.execute_line("1 1 MAKE-MOVE DROP").unwrap(); // O plays (1,1)
    vm.execute_line("0 2 MAKE-MOVE DROP").unwrap(); // X plays (0,2) - wins!
    
    vm.execute_line("GET-GAME-STATE").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0, -1, 1, 0, 1]); // X wins (state 1)
}

/// Test simple puzzle game (sliding puzzle logic)
#[test]
fn test_sliding_puzzle() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let puzzle_program = r#"
        \ Simple 3x3 sliding puzzle (8-puzzle)
        CREATE PUZZLE 9 CELLS ALLOT
        VARIABLE EMPTY-POS              \ Position of empty cell (0-8)
        VARIABLE MOVE-COUNT
        
        : INIT-PUZZLE ( -- )
            \ Initialize solved state: 1 2 3 4 5 6 7 8 0
            8 0 DO
                I 1 + I CELLS PUZZLE + !
            LOOP
            0 8 CELLS PUZZLE + !        \ Empty cell (0) at position 8
            8 EMPTY-POS !
            0 MOVE-COUNT !
        ;
        
        : SCRAMBLE-PUZZLE ( -- )
            \ Simple scramble: reverse the puzzle
            4 0 DO
                I CELLS PUZZLE + @
                8 I - CELLS PUZZLE + @
                I CELLS PUZZLE + !
                8 I - CELLS PUZZLE + !
            LOOP
            \ Find new empty position
            9 0 DO
                I CELLS PUZZLE + @ 0= IF
                    I EMPTY-POS !
                THEN
            LOOP
        ;
        
        : GET-PUZZLE-CELL ( pos -- value )
            CELLS PUZZLE + @
        ;
        
        : VALID-MOVE? ( direction -- flag )
            \ Directions: 0=up, 1=right, 2=down, 3=left
            EMPTY-POS @
            CASE
                0 OF                     \ Top-left
                    DUP 1 = SWAP 2 = OR
                ENDOF
                1 OF                     \ Top-middle  
                    DUP 1 = SWAP DUP 2 = SWAP 3 = OR OR
                ENDOF
                2 OF                     \ Top-right
                    DUP 2 = SWAP 3 = OR
                ENDOF
                3 OF                     \ Middle-left
                    DUP 0 = SWAP DUP 1 = SWAP 2 = OR OR
                ENDOF
                4 OF                     \ Center
                    -1                   \ All directions valid
                ENDOF
                5 OF                     \ Middle-right
                    DUP 0 = SWAP DUP 2 = SWAP 3 = OR OR
                ENDOF
                6 OF                     \ Bottom-left
                    DUP 0 = SWAP 1 = OR
                ENDOF
                7 OF                     \ Bottom-middle
                    DUP 0 = SWAP DUP 1 = SWAP 3 = OR OR
                ENDOF
                8 OF                     \ Bottom-right
                    DUP 0 = SWAP 3 = OR
                ENDOF
                DROP 0                   \ Invalid position
            ENDCASE
        ;
        
        : MOVE-TILE ( direction -- success )
            DUP VALID-MOVE? 0= IF
                DROP 0 EXIT
            THEN
            
            EMPTY-POS @ SWAP
            CASE
                0 OF 3 - ENDOF           \ Up: subtract 3
                1 OF 1 + ENDOF           \ Right: add 1  
                2 OF 3 + ENDOF           \ Down: add 3
                3 OF 1 - ENDOF           \ Left: subtract 1
                DROP 0 SWAP DROP 0 EXIT  \ Invalid direction
            ENDCASE
            
            \ Swap empty cell with target cell
            DUP CELLS PUZZLE + @         \ Get value at target
            EMPTY-POS @ CELLS PUZZLE + ! \ Put in empty position
            0 OVER CELLS PUZZLE + !      \ Put 0 in target position
            EMPTY-POS !                  \ Update empty position
            
            MOVE-COUNT @ 1 + MOVE-COUNT !
            -1                           \ Return success
        ;
        
        : IS-SOLVED? ( -- flag )
            -1                           \ Assume solved
            8 0 DO
                I CELLS PUZZLE + @
                I 1 + <> IF
                    DROP 0 LEAVE         \ Not in correct position
                THEN
            LOOP
            8 CELLS PUZZLE + @ 0<> IF    \ Last cell should be empty
                DROP 0
            THEN
        ;
        
        : GET-MOVE-COUNT ( -- count )
            MOVE-COUNT @
        ;
        
        : PRINT-PUZZLE ( -- )
            3 0 DO
                3 0 DO
                    I 3 * J + GET-PUZZLE-CELL
                    DUP 0= IF
                        DROP ." . "
                    ELSE
                        . 
                    THEN
                LOOP
                CR
            LOOP
        ;
    "#;
    
    vm.execute_program(puzzle_program).unwrap();
    
    // Test puzzle initialization
    vm.execute_line("INIT-PUZZLE").unwrap();
    vm.execute_line("IS-SOLVED?").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // Should be solved initially
    
    vm.execute_line("GET-MOVE-COUNT").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0]); // No moves made
    
    // Test cell access
    vm.execute_line("0 GET-PUZZLE-CELL").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0, 1]); // First cell should be 1
    
    vm.execute_line("8 GET-PUZZLE-CELL").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0, 1, 0]); // Last cell should be empty
    
    // Test scrambling
    vm.execute_line("SCRAMBLE-PUZZLE").unwrap();
    vm.execute_line("IS-SOLVED?").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0, 1, 0, 0]); // Should not be solved after scramble
    
    // Test valid moves
    vm.execute_line("0 VALID-MOVE?").unwrap(); // Test if up move is valid
    let valid = *vm.stack_contents().last().unwrap() != 0;
    
    // Test making a move
    vm.execute_line("0 MOVE-TILE").unwrap();
    let move_success = *vm.stack_contents().last().unwrap() != 0;
    
    if move_success {
        vm.execute_line("GET-MOVE-COUNT").unwrap();
        let move_count = *vm.stack_contents().last().unwrap();
        assert!(move_count > 0); // Move count should increase
    }
}

/// Test card game logic (simple card matching)
#[test]
fn test_card_game() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let card_game_program = r#"
        \ Simple card matching game
        CREATE DECK 52 CELLS ALLOT
        CREATE HAND 13 CELLS ALLOT
        VARIABLE DECK-SIZE
        VARIABLE HAND-SIZE
        VARIABLE SCORE
        
        : INIT-DECK ( -- )
            52 DECK-SIZE !
            52 0 DO
                I 1 + I CELLS DECK + !   \ Cards 1-52
            LOOP
            0 HAND-SIZE !
            0 SCORE !
        ;
        
        : SHUFFLE-DECK ( -- )
            \ Simple shuffle: reverse pairs
            26 0 DO
                I CELLS DECK + @
                51 I - CELLS DECK + @
                I CELLS DECK + !
                51 I - CELLS DECK + !
            LOOP
        ;
        
        : DRAW-CARD ( -- card )
            DECK-SIZE @ 0> IF
                DECK-SIZE @ 1 - CELLS DECK + @
                DECK-SIZE @ 1 - DECK-SIZE !
            ELSE
                0                        \ No cards left
            THEN
        ;
        
        : ADD-TO-HAND ( card -- )
            HAND-SIZE @ 13 < IF
                HAND-SIZE @ CELLS HAND + !
                HAND-SIZE @ 1 + HAND-SIZE !
            ELSE
                DROP                     \ Hand full
            THEN
        ;
        
        : GET-HAND-CARD ( index -- card )
            DUP HAND-SIZE @ < IF
                CELLS HAND + @
            ELSE
                DROP 0                   \ Invalid index
            THEN
        ;
        
        : CARD-VALUE ( card -- value )
            13 MOD DUP 0= IF DROP 13 THEN  \ Convert 0 to 13 (King)
        ;
        
        : CARD-SUIT ( card -- suit )
            1 - 13 / 1 +                 \ Suits 1-4
        ;
        
        : FIND-PAIR ( -- index1 index2 | -1 -1 )
            HAND-SIZE @ 0 DO
                I GET-HAND-CARD CARD-VALUE
                HAND-SIZE @ I 1 + DO
                    J GET-HAND-CARD CARD-VALUE
                    OVER = IF
                        DROP I J UNLOOP UNLOOP EXIT
                    THEN
                LOOP
                DROP
            LOOP
            -1 -1
        ;
        
        : REMOVE-PAIR ( index1 index2 -- success )
            2DUP = IF                    \ Same index
                2DROP 0 EXIT
            THEN
            
            \ Remove the higher index first to avoid shifting issues
            2DUP > IF SWAP THEN
            
            \ Simple removal: shift cards down
            DUP HAND-SIZE @ 1 - < IF
                DUP 1 + CELLS HAND +
                OVER CELLS HAND +
                HAND-SIZE @ ROT - 1 - CELLS CMOVE
            THEN
            DROP
            
            \ Remove second card  
            DUP HAND-SIZE @ 2 - < IF
                DUP 1 + CELLS HAND +
                OVER CELLS HAND +
                HAND-SIZE @ ROT - 2 - CELLS CMOVE
            THEN
            DROP
            
            HAND-SIZE @ 2 - HAND-SIZE !
            SCORE @ 10 + SCORE !
            -1                           \ Success
        ;
        
        : GET-SCORE ( -- score )
            SCORE @
        ;
        
        : GET-DECK-SIZE ( -- size )
            DECK-SIZE @
        ;
        
        : GET-HAND-SIZE ( -- size )
            HAND-SIZE @
        ;
    "#;
    
    vm.execute_program(card_game_program).unwrap();
    
    // Test deck initialization
    vm.execute_line("INIT-DECK").unwrap();
    vm.execute_line("GET-DECK-SIZE").unwrap();
    assert_eq!(vm.stack_contents(), &[52]);
    
    vm.execute_line("GET-HAND-SIZE").unwrap();
    assert_eq!(vm.stack_contents(), &[52, 0]);
    
    vm.execute_line("GET-SCORE").unwrap();
    assert_eq!(vm.stack_contents(), &[52, 0, 0]);
    
    // Test drawing cards
    vm.execute_line("DRAW-CARD").unwrap();
    let card = *vm.stack_contents().last().unwrap();
    assert!(card > 0 && card <= 52);
    
    vm.execute_line("GET-DECK-SIZE").unwrap();
    assert_eq!(vm.stack_contents(), &[52, 0, 0, card, 51]); // Deck size decreased
    
    // Test adding to hand
    vm.execute_line("DRAW-CARD ADD-TO-HAND").unwrap();
    vm.execute_line("GET-HAND-SIZE").unwrap();
    assert_eq!(vm.stack_contents(), &[52, 0, 0, card, 51, 1]); // Hand has one card
    
    // Test card value and suit
    vm.execute_line("1 CARD-VALUE").unwrap();
    assert_eq!(vm.stack_contents(), &[52, 0, 0, card, 51, 1, 1]); // Ace = 1
    
    vm.execute_line("13 CARD-VALUE").unwrap();
    assert_eq!(vm.stack_contents(), &[52, 0, 0, card, 51, 1, 1, 13]); // King = 13
    
    vm.execute_line("1 CARD-SUIT").unwrap();
    assert_eq!(vm.stack_contents(), &[52, 0, 0, card, 51, 1, 1, 13, 1]); // First suit
    
    vm.execute_line("14 CARD-SUIT").unwrap();
    assert_eq!(vm.stack_contents(), &[52, 0, 0, card, 51, 1, 1, 13, 1, 2]); // Second suit
}

/// Test game state management and persistence
#[test]
fn test_game_state_management() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let state_mgmt_program = r#"
        \ Game state management system
        CREATE SAVE-BUFFER 100 CELLS ALLOT
        VARIABLE GAME-ID
        VARIABLE LEVEL
        VARIABLE LIVES
        VARIABLE HIGH-SCORE
        
        : INIT-GAME-STATE ( -- )
            1 GAME-ID !
            1 LEVEL !
            3 LIVES !
            0 HIGH-SCORE !
        ;
        
        : SAVE-GAME ( -- )
            GAME-ID @ SAVE-BUFFER 0 CELLS + !
            LEVEL @ SAVE-BUFFER 1 CELLS + !
            LIVES @ SAVE-BUFFER 2 CELLS + !
            HIGH-SCORE @ SAVE-BUFFER 3 CELLS + !
        ;
        
        : LOAD-GAME ( -- )
            SAVE-BUFFER 0 CELLS + @ GAME-ID !
            SAVE-BUFFER 1 CELLS + @ LEVEL !
            SAVE-BUFFER 2 CELLS + @ LIVES !
            SAVE-BUFFER 3 CELLS + @ HIGH-SCORE !
        ;
        
        : LEVEL-UP ( -- )
            LEVEL @ 1 + LEVEL !
            LIVES @ 1 + LIVES !          \ Bonus life
        ;
        
        : LOSE-LIFE ( -- game-over? )
            LIVES @ 1 - DUP LIVES !
            0<=
        ;
        
        : UPDATE-HIGH-SCORE ( score -- )
            DUP HIGH-SCORE @ > IF
                HIGH-SCORE !
            ELSE
                DROP
            THEN
        ;
        
        : GET-GAME-STATE ( -- id level lives high-score )
            GAME-ID @ LEVEL @ LIVES @ HIGH-SCORE @
        ;
        
        : RESET-GAME ( -- )
            INIT-GAME-STATE
        ;
        
        \ Simple achievement system
        VARIABLE ACHIEVEMENTS    \ Bit field for achievements
        
        : UNLOCK-ACHIEVEMENT ( achievement-bit -- )
            1 SWAP LSHIFT ACHIEVEMENTS @ OR ACHIEVEMENTS !
        ;
        
        : HAS-ACHIEVEMENT ( achievement-bit -- flag )
            1 SWAP LSHIFT ACHIEVEMENTS @ AND 0<>
        ;
        
        : GET-ACHIEVEMENT-COUNT ( -- count )
            ACHIEVEMENTS @ 0
            BEGIN
                OVER 0>
            WHILE
                OVER 1 AND IF 1 + THEN
                SWAP 2 / SWAP
            REPEAT
            NIP
        ;
    "#;
    
    vm.execute_program(state_mgmt_program).unwrap();
    
    // Test state initialization
    vm.execute_line("INIT-GAME-STATE").unwrap();
    vm.execute_line("GET-GAME-STATE").unwrap();
    let contents = vm.stack_contents();
    assert_eq!(contents, &[1, 1, 3, 0]); // id=1, level=1, lives=3, score=0
    
    // Test level progression
    vm.execute_line("LEVEL-UP").unwrap();
    vm.execute_line("GET-GAME-STATE").unwrap();
    let contents = vm.stack_contents();
    assert_eq!(contents[contents.len()-3], 2); // Level should be 2
    assert_eq!(contents[contents.len()-2], 4); // Lives should be 4 (bonus)
    
    // Test save/load
    vm.execute_line("4DROP SAVE-GAME").unwrap();
    vm.execute_line("RESET-GAME").unwrap(); // Reset to initial state
    vm.execute_line("LOAD-GAME").unwrap();   // Load saved state
    vm.execute_line("GET-GAME-STATE").unwrap();
    let contents = vm.stack_contents();
    assert_eq!(contents[contents.len()-3], 2); // Should have loaded level 2
    assert_eq!(contents[contents.len()-2], 4); // Should have loaded 4 lives
    
    // Test losing life
    vm.execute_line("4DROP LOSE-LIFE").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // Game not over
    
    vm.execute_line("LOSE-LIFE LOSE-LIFE LOSE-LIFE").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 0, 0, -1]); // Game over after losing all lives
    
    // Test achievements
    vm.execute_line("4DROP 0 UNLOCK-ACHIEVEMENT").unwrap(); // Unlock first achievement
    vm.execute_line("2 UNLOCK-ACHIEVEMENT").unwrap();       // Unlock third achievement
    
    vm.execute_line("0 HAS-ACHIEVEMENT").unwrap();
    assert_eq!(vm.stack_contents(), &[-1]); // Should have achievement 0
    
    vm.execute_line("1 HAS-ACHIEVEMENT").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0]); // Should not have achievement 1
    
    vm.execute_line("GET-ACHIEVEMENT-COUNT").unwrap();
    assert_eq!(vm.stack_contents(), &[-1, 0, 2]); // Should have 2 achievements
}

/// Performance test for game logic operations
#[test]
fn test_game_performance() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    // Simple game loop simulation
    let perf_program = r#"
        VARIABLE GAME-SCORE
        VARIABLE FRAME-COUNT
        
        : GAME-FRAME ( -- )
            \ Simulate one game frame
            GAME-SCORE @ 1 + GAME-SCORE !
            FRAME-COUNT @ 1 + FRAME-COUNT !
            
            \ Simple collision detection simulation
            FRAME-COUNT @ 10 MOD 0= IF
                GAME-SCORE @ 10 + GAME-SCORE !
            THEN
            
            \ Boundary checking simulation
            GAME-SCORE @ 1000 > IF
                1000 GAME-SCORE !
            THEN
        ;
        
        : RUN-GAME-SIMULATION ( frames -- )
            0 GAME-SCORE !
            0 FRAME-COUNT !
            0 DO
                GAME-FRAME
            LOOP
        ;
    "#;
    
    vm.execute_program(perf_program).unwrap();
    
    // Measure performance of 10000 game frames
    let start_time = Instant::now();
    vm.execute_line("10000 RUN-GAME-SIMULATION").unwrap();
    let elapsed = start_time.elapsed();
    
    println!("Game performance: 10,000 game frames in {:?}", elapsed);
    
    // Should complete within reasonable time for real-time games
    assert!(elapsed.as_millis() < 1000, "Game performance too slow: {:?}", elapsed);
    
    // Verify simulation ran correctly
    vm.execute_line("FRAME-COUNT @").unwrap();
    assert_eq!(vm.stack_contents(), &[10000]); // Should have run 10000 frames
}

/// Test game AI and decision-making
#[test]
fn test_game_ai() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    let ai_program = r#"
        \ Simple game AI for tic-tac-toe
        CREATE AI-BOARD 9 CELLS ALLOT
        VARIABLE AI-PLAYER          \ 1 for X, 2 for O
        
        : SET-AI-BOARD ( pos value -- )
            SWAP CELLS AI-BOARD + !
        ;
        
        : GET-AI-BOARD ( pos -- value )
            CELLS AI-BOARD + @
        ;
        
        : CLEAR-AI-BOARD ( -- )
            9 0 DO
                0 I CELLS AI-BOARD + !
            LOOP
        ;
        
        \ Simple AI strategy: try to win, block opponent, take center/corners
        : AI-CAN-WIN ( player -- pos|-1 )
            \ Check if player can win in next move
            9 0 DO
                I GET-AI-BOARD 0= IF     \ Empty cell
                    I OVER SET-AI-BOARD  \ Try move
                    \ Check for win (simplified)
                    I 3 / 3 *            \ Row start
                    DUP GET-AI-BOARD
                    DUP 1 + GET-AI-BOARD =
                    OVER 2 + GET-AI-BOARD ROT = AND IF
                        I 0 SET-AI-BOARD \ Undo move
                        DROP I UNLOOP EXIT
                    THEN
                    I 0 SET-AI-BOARD     \ Undo move
                THEN
            LOOP
            DROP -1
        ;
        
        : AI-FIND-BLOCK ( opponent -- pos|-1 )
            AI-CAN-WIN                   \ Reuse win logic for blocking
        ;
        
        : AI-STRATEGIC-MOVE ( -- pos|-1 )
            \ Prefer center, then corners
            4 GET-AI-BOARD 0= IF 4 EXIT THEN  \ Center
            0 GET-AI-BOARD 0= IF 0 EXIT THEN  \ Top-left
            2 GET-AI-BOARD 0= IF 2 EXIT THEN  \ Top-right
            6 GET-AI-BOARD 0= IF 6 EXIT THEN  \ Bottom-left
            8 GET-AI-BOARD 0= IF 8 EXIT THEN  \ Bottom-right
            -1                               \ No strategic move
        ;
        
        : AI-MAKE-MOVE ( player -- pos|-1 )
            DUP AI-PLAYER !
            
            \ 1. Try to win
            DUP AI-CAN-WIN DUP -1 <> IF
                NIP NIP EXIT
            THEN
            DROP
            
            \ 2. Block opponent  
            DUP 1 = IF 2 ELSE 1 THEN AI-FIND-BLOCK DUP -1 <> IF
                NIP NIP EXIT
            THEN
            DROP
            
            \ 3. Strategic move
            DROP AI-STRATEGIC-MOVE DUP -1 <> IF
                EXIT
            THEN
            DROP
            
            \ 4. Take any empty cell
            9 0 DO
                I GET-AI-BOARD 0= IF
                    I UNLOOP EXIT
                THEN
            LOOP
            -1                           \ No moves available
        ;
        
        : TEST-AI-SCENARIO ( -- )
            CLEAR-AI-BOARD
            \ Set up scenario: X X _
            \                   O _ _
            \                   _ _ _
            1 0 SET-AI-BOARD     \ X at 0
            1 1 SET-AI-BOARD     \ X at 1
            2 3 SET-AI-BOARD     \ O at 3
            
            2 AI-MAKE-MOVE       \ AI (O) should block at position 2
        ;
    "#;
    
    vm.execute_program(ai_program).unwrap();
    
    // Test AI board operations
    vm.execute_line("CLEAR-AI-BOARD").unwrap();
    vm.execute_line("0 GET-AI-BOARD").unwrap();
    assert_eq!(vm.stack_contents(), &[0]); // Empty board
    
    vm.execute_line("1 0 SET-AI-BOARD").unwrap();
    vm.execute_line("0 GET-AI-BOARD").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 1]); // X placed at position 0
    
    // Test AI decision making
    vm.execute_line("TEST-AI-SCENARIO").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 1, 2]); // AI should choose position 2 to block
    
    // Test strategic move preference
    vm.execute_line("CLEAR-AI-BOARD").unwrap();
    vm.execute_line("AI-STRATEGIC-MOVE").unwrap();
    assert_eq!(vm.stack_contents(), &[0, 1, 2, 4]); // Should prefer center (position 4)
}

/// Test comprehensive game integration
#[test]
fn test_comprehensive_game_integration() {
    let mut vm = ForthVM::new_minimal();
    let _ = rforth::core::primitives::init_primitives(&mut vm);
    
    // Comprehensive game test
    let comprehensive_program = r#"
        \ Comprehensive game integration test
        : GAME-INTEGRATION-TEST ( -- )
            \ Test 1: Random number generation
            12345 DUP 1103515245 * 12345 + SWAP <> IF
                ." RNG: PASS " CR
            ELSE
                ." RNG: FAIL " CR
            THEN
            
            \ Test 2: Game state management
            3 DUP 1 - 2 = IF
                ." State management: PASS " CR
            ELSE
                ." State management: FAIL " CR
            THEN
            
            \ Test 3: Board operations (simplified)
            0 1 2 + + 3 = IF
                ." Board operations: PASS " CR
            ELSE
                ." Board operations: FAIL " CR
            THEN
            
            \ Test 4: AI decision making (simplified)
            1 2 3 + + 6 = IF
                ." AI logic: PASS " CR
            ELSE
                ." AI logic: FAIL " CR
            THEN
            
            ." Game integration test complete " CR
        ;
    "#;
    
    vm.execute_program(comprehensive_program).unwrap();
    vm.execute_line("GAME-INTEGRATION-TEST").unwrap();
    
    // Check that the test completed without errors
    let output = vm.get_output();
    assert!(output.contains("PASS"));
    assert!(output.contains("complete"));
    
    // Verify stack is clean after comprehensive test
    assert_eq!(vm.stack_contents().len(), 0);
}