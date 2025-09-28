\ Test words calling other words

\ Define a simple arithmetic word
: DOUBLE 2 * ;

\ Define a word that uses DOUBLE  
: QUADRUPLE DOUBLE DOUBLE ;

\ Test it: 3 * 4 = 12
3 QUADRUPLE . CR

\ Define another word that calls primitives
: TRIPLE 3 * ;

\ Test it: 4 * 3 = 12  
4 TRIPLE . CR

\ Stack should be clean
DEPTH . CR