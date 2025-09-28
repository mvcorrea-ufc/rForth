\ Test file I/O for saving and loading word definitions

\ Define some words to test
: DOUBLE 2 * ;
: QUADRUPLE DOUBLE DOUBLE ;
: TRIPLE 3 * ;

\ Test the words before saving
5 DOUBLE . CR
3 QUADRUPLE . CR
4 TRIPLE . CR

\ Save the words to a file
SAVE-WORDS

\ Test that words still work after saving
6 DOUBLE . CR