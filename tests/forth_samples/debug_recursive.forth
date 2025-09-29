\ Test recursive and deferred calls
CLEAR
.S

\ Test simple word definition
: HELPER 3 * ;
.S

\ Test word calling another word  
: CALLER HELPER 2 + ;
.S

\ Test execution
5 CALLER
.S
.