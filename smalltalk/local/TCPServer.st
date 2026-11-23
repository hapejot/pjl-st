Object subclass: TCPServerSocket [
    TCPServerSocket class >> on: port [
        <primitive: VMpr_TCPServerSocket_on>
        self error: 'TCP server socket could not be opened'
    ]

    accept [
        <primitive: VMpr_TCPServerSocket_accept>
        self error: 'TCP accept failed'
    ]
]

Object subclass: TCPStreamSocket [
    read [
        <primitive: VMpr_TCPStreamSocket_read>
        self error: 'TCP read failed'
    ]

    write: text [
        <primitive: VMpr_TCPStreamSocket_write>
        self error: 'TCP write failed'
    ]

    close [
        <primitive: VMpr_TCPStreamSocket_close>
    ]
]

Object subclass: HTTPServer [
    HTTPServer class >> serveOn: port do: handler [
        | listener stream request body |
        listener := TCPServerSocket on: port.
        [true] whileTrue: [
            stream := listener accept.
            request := stream read.
            request isNil
                ifFalse: [
                    body := handler value: request.
                    stream write: (self responseFor: body).
                    stream close
                ]
        ]
    ]

    HTTPServer class >> responseFor: body [
        | text crlf |
        body isString
            ifTrue: [text := body]
            ifFalse: [text := body printString].
        crlf := Character cr asString, Character nl asString.
        ^'HTTP/1.1 200 OK', crlf,
            'Content-Type: text/plain; charset=utf-8', crlf,
            'Content-Length: ', text size printString, crlf,
            'Connection: close', crlf, crlf,
            text
    ]
]
