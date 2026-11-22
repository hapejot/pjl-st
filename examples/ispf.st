Object subclass: IspfDataset [
    | name owner description |

    IspfDataset class >> name: aName owner: anOwner description: aDescription [
        ^self basicNew initializeName: aName owner: anOwner description: aDescription
    ]

    initializeName: aName owner: anOwner description: aDescription [
        name := aName.
        owner := anOwner.
        description := aDescription.
        ^self
    ]

    name [ ^name ]
    owner [ ^owner ]
    description [ ^description ]
]

Object subclass: IspfModel [
    | datasets selectedIndex running |

    IspfModel class >> new [ ^self basicNew initialize ]

    initialize [
        datasets := OrderedCollection new.
        datasets add: (IspfDataset name: 'PJL.PROJECTS'
            owner: 'PJHAPE' description: 'Aktive Smalltalk-Projekte.').
        datasets add: (IspfDataset name: 'PJL.SOURCES'
            owner: 'PJHAPE' description: 'Quellcode und Arbeitsbereiche.').
        datasets add: (IspfDataset name: 'PJL.SAMPLES'
            owner: 'PJHAPE' description: 'Ausfuehrbare Beispiele.').
        datasets add: (IspfDataset name: 'TEAM.LIBRARY'
            owner: 'TEAM' description: 'Gemeinsame Bibliothek.').
        selectedIndex := 1.
        running := true.
        ^self
    ]

    datasets [ ^datasets ]
    selectedIndex [ ^selectedIndex ]
    selectedDataset [ ^datasets at: selectedIndex ]
    running [ ^running ]

    selectPrevious [
        selectedIndex > 1 ifTrue: [selectedIndex := selectedIndex - 1].
        ^self
    ]

    selectNext [
        selectedIndex < datasets size ifTrue: [selectedIndex := selectedIndex + 1].
        ^self
    ]

    quit [ running := false. ^self ]
]

Object subclass: IspfViewComponent [
    | column row text color |

    initializeColumn: aColumn row: aRow text: aText color: aColor [
        column := aColumn.
        row := aRow.
        text := aText.
        color := aColor.
        ^self
    ]

    drawOn: screen [
        screen foreground: color.
        screen moveToColumn: column row: row.
        screen write: text.
        ^self
    ]

    updateOn: screen model: model [ ^self ]
]

IspfViewComponent subclass: IspfTitle [
    IspfTitle class >> text: aText [
        ^self basicNew initializeColumn: 1 row: 0 text: aText color: #cyan
    ]
]

IspfViewComponent subclass: IspfLabel [
    IspfLabel class >> at: aColumn row: aRow text: aText color: aColor [
        ^self basicNew initializeColumn: aColumn row: aRow text: aText color: aColor
    ]
]

IspfViewComponent subclass: IspfFooter [
    IspfFooter class >> at: aColumn row: aRow text: aText [
        ^self basicNew initializeColumn: aColumn row: aRow text: aText color: #cyan
    ]
]

Object subclass: IspfView [
    | components |

    initialize [
        components := OrderedCollection new.
        self initializeComponents.
        ^self
    ]

    initializeComponents [ ^self subclassResponsibility ]
    minimumColumns [ ^72 ]
    minimumRows [ ^20 ]

    add: aComponent [
        components add: aComponent.
        ^self
    ]

    canDisplayOn: screen withSize: dimensions [
        ^(dimensions at: 1) >= self minimumColumns
            and: [(dimensions at: 2) >= self minimumRows]
    ]

    drawOn: screen model: model [
        screen background: #black.
        screen clear.
        components do: [:component | component drawOn: screen].
        self updateOn: screen model: model.
        ^self
    ]

    updateOn: screen model: model [
        components do: [:component | component updateOn: screen model: model].
        screen showCursor.
        ^self
    ]

    drawTooSmallOn: screen withSize: dimensions [
        | columns rows message |
        columns := dimensions at: 1.
        rows := dimensions at: 2.
        message := 'Terminal zu klein: mindestens 72 x 20.'.
        (columns > 0 and: [rows > 0]) ifTrue: [
            columns < message size ifTrue: [message := message copyFrom: 1 to: columns].
            screen moveToColumn: 0 row: 0.
            screen write: message
        ].
        ^self
    ]

    handleKey: key modifiers: modifiers model: model application: application [
        ^self
    ]
]

IspfView subclass: IspfListView [
    IspfListView class >> new [ ^self basicNew initialize ]

    initializeComponents [
        self add: (IspfTitle text: '------------------ DATASET-LISTE ------------------').
        self add: (IspfLabel at: 1 row: 3 text: 'Name' color: #white).
        self add: (IspfLabel at: 34 row: 3 text: 'Owner' color: #white).
        self add: (IspfFooter at: 1 row: 18
            text: 'Pfeil hoch/runter Auswahl   Enter Details   F3 Ende').
        self add: (IspfFooter at: 1 row: 19
            text: '----------------------------------------------------').
        ^self
    ]

    updateOn: screen model: model [
        | datasets |
        datasets := model datasets.
        1 to: datasets size do: [:index |
            | dataset marker |
            dataset := datasets at: index.
            marker := index = model selectedIndex ifTrue: ['>'] ifFalse: [' '].
            screen moveToColumn: 1 row: 4 + index.
            screen foreground: #green.
            screen write: marker, ' ', dataset name.
            screen moveToColumn: 34 row: 4 + index.
            screen write: dataset owner
        ].
        screen showCursor.
        ^self
    ]

    handleKey: key modifiers: modifiers model: model application: application [
        key = #up ifTrue: [model selectPrevious].
        key = #down ifTrue: [model selectNext].
        key = #enter ifTrue: [application showDetail].
        ((key = #escape) or: [key = 3]) ifTrue: [model quit].
        ^self
    ]
]

IspfView subclass: IspfDetailView [
    IspfDetailView class >> new [ ^self basicNew initialize ]

    initializeComponents [
        self add: (IspfTitle text: '------------------ DATASET-DETAIL ------------------').
        self add: (IspfLabel at: 1 row: 3 text: 'Name:' color: #white).
        self add: (IspfLabel at: 1 row: 5 text: 'Owner:' color: #white).
        self add: (IspfLabel at: 1 row: 7 text: 'Beschreibung:' color: #white).
        self add: (IspfFooter at: 1 row: 18
            text: 'F3/Backspace Zurueck   Esc Ende').
        self add: (IspfFooter at: 1 row: 19
            text: '----------------------------------------------------').
        ^self
    ]

    updateOn: screen model: model [
        | dataset |
        dataset := model selectedDataset.
        screen foreground: #green.
        screen moveToColumn: 15 row: 3.
        screen write: dataset name.
        screen moveToColumn: 15 row: 5.
        screen write: dataset owner.
        screen moveToColumn: 15 row: 7.
        screen write: dataset description.
        screen showCursor.
        ^self
    ]

    handleKey: key modifiers: modifiers model: model application: application [
        ((key = #backspace) or: [key = 3]) ifTrue: [application back].
        key = #escape ifTrue: [model quit].
        ^self
    ]
]

Object subclass: IspfApplication [
    | model view screen redraw history |

    IspfApplication class >> on: aScreen [
        ^self basicNew initializeOn: aScreen
    ]

    initializeOn: aScreen [
        screen := aScreen.
        model := IspfModel new.
        view := IspfListView new.
        history := OrderedCollection new.
        redraw := true.
        ^self
    ]

    navigateTo: aView [
        history add: view.
        view := aView.
        redraw := true.
        ^self
    ]

    showDetail [ ^self navigateTo: IspfDetailView new ]

    back [
        history size > 0 ifTrue: [
            view := history removeLast.
            redraw := true
        ].
        ^self
    ]

    run [
        screen hideCursor.
        [model running] whileTrue: [self cycle].
        ^nil
    ]

    cycle [
        | dimensions event |
        dimensions := screen size.
        (view canDisplayOn: screen withSize: dimensions) ifTrue: [
            redraw
                ifTrue: [
                    view drawOn: screen model: model.
                    redraw := false
                ]
                ifFalse: [view updateOn: screen model: model]
        ] ifFalse: [
            view drawTooSmallOn: screen withSize: dimensions
        ].
        event := screen nextEvent.
        (event at: 1) = #resize ifTrue: [redraw := true].
        (event at: 1) = #key ifTrue: [
            ((event at: 4) = #release) ifFalse: [
                view handleKey: (event at: 2) modifiers: (event at: 3)
                    model: model application: self
            ]
        ].
        ^self
    ]
]

Terminal with: [:screen | (IspfApplication on: screen) run].
^nil
