\ Test step by step

\ First, check basic arithmetic works
5 2 * .
CR

\ Then define a word
: DOUBLE 2 * ;

\ Now try to use it
5 DOUBLE .
CR