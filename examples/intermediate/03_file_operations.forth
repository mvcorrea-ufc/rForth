\ =============================================================================
\ File Operations and Persistence - Intermediate Level
\ =============================================================================
\ Learn how to save and load your Forth programs to files. Master the
\ file I/O system for creating persistent applications and sharing your
\ word definitions across sessions.
\
\ HOW TO RUN: cargo run -- examples/intermediate/03_file_operations.forth
\ ALSO USED AS: System test for file I/O and word persistence functionality
\ =============================================================================

.\" File Operations and Persistence!\" CR CR

\ =============================================================================
\ LESSON 1: Understanding File Persistence
\ =============================================================================
.\" LESSON 1: Why File Persistence Matters\" CR
.\" -------------------------------------\" CR

.\" When you create words, they exist only in memory during your session.\" CR
.\" File operations let you save your work and reload it later!\" CR CR

.\" Let's create some words that we'll want to save:\" CR

\ Mathematical utilities
: SQUARE DUP * ;
: CUBE DUP SQUARE * ;
: FACTORIAL 
  DUP 1 <= IF 
    DROP 1 
  ELSE 
    1 SWAP 1 + 1 DO I * LOOP 
  THEN 
;

\ Geometric calculations  
: CIRCLE-AREA 
  SQUARE 314159 * 100000 / 
;

: RECTANGLE-AREA 
  * 
;

: TRIANGLE-AREA 
  * 2 / 
;

\ Text processing utilities
: IS-DIGIT 
  DUP 48 >= SWAP 57 <= AND 
;

: TO-UPPER 
  DUP 97 >= OVER 122 <= AND IF 
    32 - 
  THEN 
;

.\" Testing our words before saving:\" CR
5 SQUARE . .\" 5² = 25\" CR
4 CUBE . .\" 4³ = 64\" CR  
5 FACTORIAL . .\" 5! = 120\" CR
3 CIRCLE-AREA . .\" Circle area (r=3) ≈ 28\" CR
6 4 RECTANGLE-AREA . .\" Rectangle area (6×4) = 24\" CR
8 5 TRIANGLE-AREA . .\" Triangle area (b=8,h=5) = 20\" CR
51 IS-DIGIT . .\" '3' is digit? true\" CR
97 TO-UPPER . EMIT .\" 'a' to upper = A\" CR CR

.\" ✅ Created words ready for saving!\" CR CR

\ =============================================================================
\ LESSON 2: Saving Words to Files
\ =============================================================================
.\" LESSON 2: Using SAVE-WORDS\" CR
.\" --------------------------\" CR

.\" SAVE-WORDS saves all your user-defined words to a file\" CR
.\" The file is called 'words.forth' and uses standard Forth syntax\" CR CR

.\" Saving all our defined words...\" CR
SAVE-WORDS

.\" The SAVE-WORDS command creates a file with all our word definitions.\" CR
.\" You can open 'words.forth' in any text editor to see the saved words!\" CR CR

.\" ✅ Words saved to file!\" CR CR

\ =============================================================================
\ LESSON 3: Enhanced Export Format
\ =============================================================================
.\" LESSON 3: Using EXPORT-WORDS\" CR
.\" ----------------------------\" CR

.\" EXPORT-WORDS creates a nicely formatted file with metadata\" CR
.\" The file is called 'exported_words.forth' with enhanced formatting\" CR CR

.\" Exporting words with enhanced formatting...\" CR
EXPORT-WORDS

.\" EXPORT-WORDS creates a more readable file with:\" CR
.\" • Header comments with date and metadata\" CR
.\" • Organized word definitions\" CR
.\" • Better formatting for sharing\" CR CR

.\" ✅ Words exported with enhanced formatting!\" CR CR

\ =============================================================================
\ LESSON 4: Loading Words from Files
\ =============================================================================
.\" LESSON 4: Using LOAD-WORDS\" CR
.\" --------------------------\" CR

.\" To demonstrate loading, let's imagine we started a new session...\" CR
.\" In a real scenario, you would:\" CR
.\" 1. Exit rForth (with BYE)\" CR
.\" 2. Restart rForth\" CR
.\" 3. Use LOAD-WORDS to restore your definitions\" CR CR

.\" LOAD-WORDS reads the 'words.forth' file and recreates all definitions\" CR
.\" Let's load our words:\" CR
LOAD-WORDS

.\" Now we can use our loaded words:\" CR
6 SQUARE . .\" 6² = 36 (loaded word working!)\" CR
3 CUBE . .\" 3³ = 27 (loaded word working!)\" CR CR

.\" ✅ Words loaded from file!\" CR CR

\ =============================================================================
\ LESSON 5: Using IMPORT-WORDS
\ =============================================================================
.\" LESSON 5: Using IMPORT-WORDS\" CR
.\" ----------------------------\" CR

.\" IMPORT-WORDS loads from the enhanced 'exported_words.forth' file\" CR
.\" This is useful for loading words exported from other sessions\" CR CR

.\" Importing from enhanced export file...\" CR
IMPORT-WORDS

.\" Testing imported words:\" CR
7 FACTORIAL . .\" 7! = 5040 (imported word working!)\" CR
4 CIRCLE-AREA . .\" Circle area (r=4) ≈ 50 (imported word working!)\" CR CR

.\" ✅ Words imported from enhanced file!\" CR CR

\ =============================================================================
\ LESSON 6: File Workflow Patterns
\ =============================================================================
.\" LESSON 6: Practical Workflows\" CR
.\" -----------------------------\" CR

.\" Here are common file operation workflows:\" CR CR

.\" Workflow 1: Development Session\" CR
.\" 1. Create and test words interactively\" CR
.\" 2. Save with SAVE-WORDS when satisfied\" CR
.\" 3. Continue development or exit\" CR

.\" Workflow 2: Sharing Code\" CR  
.\" 1. Develop words in your session\" CR
.\" 2. Use EXPORT-WORDS for clean sharing format\" CR
.\" 3. Share the exported_words.forth file\" CR
.\" 4. Others use IMPORT-WORDS to load your definitions\" CR

.\" Workflow 3: Project Continuation\" CR
.\" 1. Start new session\" CR
.\" 2. Use LOAD-WORDS to restore previous work\" CR
.\" 3. Continue development\" CR
.\" 4. Save again when making progress\" CR

.\" Workflow 4: Backup and Versioning\" CR
.\" 1. Regularly save with SAVE-WORDS or EXPORT-WORDS\" CR
.\" 2. Rename files for versioning (math_utils_v1.forth)\" CR
.\" 3. Keep multiple versions for rollback\" CR

.\" ✅ File workflows understood!\" CR CR

\ =============================================================================
\ LESSON 7: Advanced File Techniques
\ =============================================================================
.\" LESSON 7: Advanced Techniques\" CR
.\" -----------------------------\" CR

.\" Let's create some specialized word libraries:\" CR

\ String processing library
: STRING-LENGTH 
  \ Simple character counter (demo)
  0 SWAP 
  BEGIN 
    DUP 0> 
  WHILE 
    1 - 
    SWAP 1 + SWAP 
  REPEAT 
  DROP 
;

: CHAR-CODE 
  \ Get ASCII code of character
  ;

\ Mathematical constants and utilities
: PI-APPROX 
  314159 100000 / 
;

: E-APPROX 
  271828 100000 / 
;

: DEGREES-TO-RADIANS 
  PI-APPROX * 180 / 
;

\ Data validation utilities
: IS-IN-RANGE 
  \ ( value min max -- flag )
  ROT DUP ROT <= SWAP ROT <= AND 
;

: VALIDATE-PERCENT 
  \ ( value -- clamped_value )
  0 100 IS-IN-RANGE IF 
    \ value is valid
  ELSE 
    DROP 0  \ invalid, return 0
  THEN 
;

.\" Testing advanced utilities:\" CR
PI-APPROX . .\" π ≈ 3.14159\" CR
E-APPROX . .\" e ≈ 2.71828\" CR
90 DEGREES-TO-RADIANS . .\" 90° ≈ 1.57 radians\" CR
50 0 100 IS-IN-RANGE . .\" 50 in [0,100]? true\" CR
150 VALIDATE-PERCENT . .\" validate 150% → 0\" CR CR

.\" Now let's save our expanded library:\" CR
SAVE-WORDS
EXPORT-WORDS

.\" ✅ Advanced libraries saved!\" CR CR

\ =============================================================================
\ LESSON 8: File Organization Tips
\ =============================================================================
.\" LESSON 8: Organization Tips\" CR
.\" ---------------------------\" CR

.\" Tips for organizing your Forth files:\" CR CR

.\" 1. Use descriptive file names:\" CR
.\" - math_utils.forth\" CR
.\" - string_processing.forth\" CR
.\" - graphics_primitives.forth\" CR

.\" 2. Group related words together:\" CR
.\" - All mathematical functions in one file\" CR
.\" - All I/O operations in another\" CR
.\" - Keep utility words separate from application logic\" CR

.\" 3. Document your word files:\" CR
.\" - Add comments explaining word purposes\" CR
.\" - Include usage examples\" CR
.\" - Note any dependencies\" CR

.\" 4. Version your important libraries:\" CR
.\" - Save snapshots before major changes\" CR
.\" - Use numbered versions (v1, v2, etc.)\" CR
.\" - Keep backups of working versions\" CR

.\" 5. Test after loading:\" CR
.\" - Always test critical words after loading\" CR
.\" - Verify complex words work correctly\" CR
.\" - Check for any missing dependencies\" CR

.\" ✅ Organization tips learned!\" CR CR

\ =============================================================================
\ VALIDATION / CONGRATULATIONS
\ =============================================================================
.\" 🎉 CONGRATULATIONS! 🎉\" CR
.\" You've mastered file operations in Forth!\" CR CR
.\" What you learned:\" CR
.\" • Why file persistence is important for development\" CR
.\" • Using SAVE-WORDS to save word definitions\" CR
.\" • Using EXPORT-WORDS for enhanced formatting\" CR
.\" • Using LOAD-WORDS to restore saved definitions\" CR
.\" • Using IMPORT-WORDS for exported files\" CR
.\" • Practical file workflow patterns\" CR
.\" • Advanced library organization techniques\" CR
.\" • File organization and versioning tips\" CR CR
.\" Next: Try examples/advanced/01_recursive_algorithms.forth\" CR
.\" You can now create persistent, shareable Forth applications!\" CR

.\" Check the files created:\" CR
.\" - words.forth (standard format)\" CR
.\" - exported_words.forth (enhanced format)\" CR