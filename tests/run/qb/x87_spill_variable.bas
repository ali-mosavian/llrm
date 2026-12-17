' Variables live across PRINT are spilled. A DOUBLE spilled as SINGLE
' counted 16777216 16777217 16777217 16777217; spilled at 80 bits, a
' variable kept the 1D-17 that BC rounds away at each assignment.
FOR x# = 16777216# TO 16777219#
  PRINT x#
NEXT
d# = 1#
s! = 1!
FOR i% = 1 TO 4
  d# = d# + 1D-17
  s! = s! + 1E-08
  PRINT i%
NEXT
PRINT d# - 1#
PRINT s! - 1!
PRINT "DONE"
