10 ON ERROR GOTO handler
20 ERROR 11
30 PRINT "done"
40 END
handler:
PRINT "error"; ERR; "at line"; ERL
RESUME NEXT
