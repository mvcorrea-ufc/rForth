\ Test new compilation-based IF/THEN/ELSE implementation

\ Test 1: Simple IF true
1 IF 42 THEN
.
CR

\ Test 2: Simple IF false
0 IF 99 THEN
88 .
CR

\ Test 3: IF-ELSE true branch
1 IF 100 ELSE 200 THEN
.
CR

\ Test 4: IF-ELSE false branch
0 IF 300 ELSE 400 THEN
.
CR