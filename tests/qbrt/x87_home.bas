' A SINGLE or DOUBLE carried round a loop is rounded at each assignment, and
' a value read after the next assignment keeps its own digits.
DECLARE SUB Sums ()
Sums
DIM a AS SINGLE, b AS SINGLE, s AS SINGLE, t AS SINGLE
FOR i% = 1 TO 30
  a = 1! / 3! + i% * 1E-07
  b = a * 3!
  s = s + a
  t = t + b - a
NEXT
PRINT s; t
END

SUB Sums
  DIM a AS SINGLE, b AS SINGLE, s AS SINGLE, t AS SINGLE
  DIM d AS DOUBLE, e AS DOUBLE
  FOR k% = 1 TO 2
    s = 0: t = 0: d = 0
    FOR i% = 1 TO 30
      a = 1! / 3! + i% * 1E-07
      b = a * 3!
      s = s + a
      t = t + b - a
      e = d / 7# + i%
      d = d + e * 1.0000001#
    NEXT
    PRINT s; t; d
  NEXT
END SUB
