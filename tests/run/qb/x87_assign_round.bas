' A DOUBLE or SINGLE variable is rounded at each assignment, as BC rounds
' it. Kept at 80 bits (no store between, no loop phi), d printed
' 474408.7181859093 and 6494703.3519651 for BC's ...094 and ...351965101,
' and s summed to 1.000001 where BC's stays 1.
d# = 22# / 7#
d# = d# * 3.7# + 1: PRINT d#
d# = d# * 3.7# + 2: PRINT d#
d# = d# * 3.7# + 3: PRINT d#
d# = d# * 3.7# + 4: PRINT d#
d# = d# * 3.7# + 5: PRINT d#
d# = d# * 3.7# + 6: PRINT d#
d# = d# * 3.7# + 7: PRINT d#
d# = d# * 3.7# + 8: PRINT d#
d# = d# * 3.7# + 9: PRINT d#
d# = d# * 3.7# + 10: PRINT d#
d# = d# * 3.7# + 11: PRINT d#
d# = d# * 3.7# + 12: PRINT d#
s! = 1!
FOR i% = 1 TO 20
  s! = s! + 5E-08
NEXT
PRINT s!
PRINT "DONE"
