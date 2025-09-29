\ Test true recursive definitions
: FACTORIAL 
  DUP 1 <= IF 
    DROP 1 
  ELSE 
    DUP 1 - FACTORIAL * 
  THEN ;

\ Test it
5 FACTORIAL .
7 FACTORIAL .

\ Test mutual recursion
: EVEN? DUP 0 = IF DROP -1 ELSE 1 - ODD? THEN ;
: ODD? DUP 0 = IF DROP 0 ELSE 1 - EVEN? THEN ;

6 EVEN? .
7 EVEN? .