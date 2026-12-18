' flags: -O2 -march=i486 --whole-program -fno-inline-functions | -Os -march=i486 --whole-program -fno-inline-functions | -O2 -march=i486 --whole-program -fno-inline-functions -fsanitize=stack
' A procedure nothing outside the program calls takes its arguments in registers and returns a LONG in EAX (calling.toml
' `private_from`); one whose frame the runtime builds (a local STRING) keeps BASIC's stack arguments: its entry B$ENRA/B$ENRD
' takes CX and BX and does not keep AX, so the first and third arguments printed 0.
DECLARE FUNCTION Mix& (a AS LONG, b AS INTEGER, c AS INTEGER)
DECLARE SUB Show (a AS INTEGER, b AS INTEGER, c AS INTEGER)
PRINT Mix&(70000, 3, -5)
Show 2, 10, 100
FUNCTION Mix& (a AS LONG, b AS INTEGER, c AS INTEGER)
  IF b > 0 THEN Mix& = Mix&(a * 2, b - 1, c + 7) + b ELSE Mix& = a + c
END FUNCTION
SUB Show (a AS INTEGER, b AS INTEGER, c AS INTEGER)
  DIM t AS STRING
  t = "v"
  PRINT t; a; b; c
  IF a > 0 THEN Show a - 1, b + 1, c + 2
END SUB
