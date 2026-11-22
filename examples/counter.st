Object subclass: Counter [
    | n |    

    Counter class >> new [ ^self basicNew ]

    with: aValue [ n := aValue ]

    inc [
        n := n + 1.
        ^n
    ]

    print [ n print. Transcript nl. ]
]

| a x |

a := Counter new with: 1.

x := a inc; inc; inc.

^x
