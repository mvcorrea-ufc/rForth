\ Test word definition system

\ Define a simple word that squares a number
: SQUARE DUP * ;

\ Test the defined word
5 SQUARE .   \ Should print: 25
CR

\ Define a word that calculates the area of a circle (simplified)
: CIRCLE-AREA DUP * 314 * 100 / ;

\ Test it
10 CIRCLE-AREA .   \ Should print: 314
CR

\ Test stack depth
DEPTH .     \ Should be 0
CR

\ Show that words are in dictionary
WORDS