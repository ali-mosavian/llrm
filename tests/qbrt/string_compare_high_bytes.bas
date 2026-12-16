' A string compares as unsigned bytes: CHR$(200) > "a" is true (-1) in BC; a signed compare read it as false.
x$ = CHR$(200): y$ = "a": z$ = CHR$(200) + "b"
PRINT x$ > y$; x$ < y$; x$ = y$; x$ >= y$; x$ <= y$; x$ <> y$
PRINT y$ < x$; z$ > x$; z$ > y$; CHR$(255) > CHR$(1); CHR$(128) < CHR$(127)
IF x$ > y$ THEN PRINT "high"
SELECT CASE x$
CASE IS > "a": PRINT "case high"
CASE ELSE: PRINT "case low"
END SELECT
