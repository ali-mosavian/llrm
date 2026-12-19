' flags: -O0 | -O1 | -O2 | -O3 | -Os
' A SHARED variable written before each recursive call and read after it: the
' innermost call's write is what the outer calls read (a routine stated
' norecurse had it localized, and each call read back its own n: 6).
DECLARE FUNCTION Depth% (n AS INTEGER)
DIM SHARED hits AS INTEGER
PRINT Depth%(3)

FUNCTION Depth% (n AS INTEGER)
    hits = n
    IF n > 0 THEN Depth% = Depth%(n - 1) + hits ELSE Depth% = 0
END FUNCTION
