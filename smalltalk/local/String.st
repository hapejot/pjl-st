ArrayedCollection subclass: String [
    <shape: #ushort>

    String class >> new: size [
        ^self basicNew: size
    ]

    isString [
        ^true
    ]

    asLowercase [
        <primitive: VMpr_Text_asLowercase>
    ]

    asUppercase [
        <primitive: VMpr_Text_asUppercase>
    ]

    trimSeparators [
        <primitive: VMpr_Text_trimSeparators>
    ]

    includesSubstring: aString [
        <primitive: VMpr_Text_includesSubstring>
    ]

    "The parts between white space, as an Array without empty strings."
    substrings [
        <primitive: VMpr_Text_substrings>
    ]

    "The parts between any of the separators, a Character or a String."
    substrings: separators [
        <primitive: VMpr_Text_substrings>
    ]

    subStrings [
        ^self substrings
    ]

    subStrings: separators [
        ^self substrings: separators
    ]

    "The Integer or Float written in the receiver, or nil."
    asNumber [
        <primitive: VMpr_Text_asNumber>
    ]

    "The Integer written in the receiver, or nil."
    asInteger [
        <primitive: VMpr_Text_asInteger>
    ]
]
