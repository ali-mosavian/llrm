' PUT's verbs in SCREEN 13 over a block whose rows differ: one row per colour, put with each verb in turn.
SCREEN 13
DEFINT A-Z
DIM a(400)
FOR i = 0 TO 20
    LINE (0, i)-(30, i), i + 1
NEXT
GET (0, 0)-(30, 20), a
CLS
PUT (10, 50), a, PSET
PUT (60, 50), a, PRESET
PUT (110, 50), a, OR
PUT (160, 50), a, AND
PUT (210, 50), a, XOR
SLEEP
