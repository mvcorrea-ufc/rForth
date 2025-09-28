\ Test basic word definition functionality
\ Currently just testing : and ; primitives

\ Test colon word (should print message)
: TESTWORD
.

\ Test semicolon word (should complete definition)
;

\ Show that TESTWORD now exists in dictionary
WORDS