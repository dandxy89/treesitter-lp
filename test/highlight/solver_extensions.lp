minimize
 obj: x
subject to
 i1: b = 1 <-> x + y <= 3
\            ^ operator
Lazy Constraints 2
\ <- keyword.type
\                ^ number
 c2: x <= 1
gencons
\ <- keyword.type
 g1: ( FuncPieces=2 ) z = POLY ( 5 x ^ 3 + 2 )
\      ^ property
\                         ^ function.builtin
\                                  ^ variable
 g2: y = PWL ( x ) : (0, 1) (2, 3)
\                    ^ punctuation.bracket
\                     ^ number
\                      ^ punctuation.delimiter
\                         ^ punctuation.bracket
Nonlinear Objective
\ <- keyword.type
 ( VARIABLE , x , -1 )
\             ^ variable
Nonlinear Constraints
\ <- keyword.type
 n1: ( LOG , -1 , -1 ) ( VARIABLE , x , 0 ) <= 5
\^ label
\      ^ function.builtin
\                                   ^ variable
PWLObj
\ <- keyword.type
 x: (1, 1) (2, 2)
\^ variable
Pwl
\ <- keyword.type
 p1: y = x 0.5 (0, 0) 2
\^ label
\    ^ variable
end
