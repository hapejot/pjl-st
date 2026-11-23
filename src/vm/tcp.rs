use std::{
    error::Error,
    io::{Read, Write},
    net::TcpListener,
    sync::{Arc, Mutex},
};

use crate::memory::{SmalltalkString, Value};

use super::execution::Execution;

type ResultValue = Result<Value, Box<dyn Error + Send + Sync>>;

pub(crate) fn primitive(
    _caller: &Execution,
    primitive: &str,
    receiver: &Value,
    args: &[Value],
) -> ResultValue {
    match (primitive, receiver, args) {
        ("VMpr_TCPServerSocket_on", Value::Class(class), [Value::Integer(port)]) => {
            if class.name()? != "TCPServerSocket" {
                return Err("TCP server primitive requires TCPServerSocket".into());
            }
            let port = u16::try_from(*port).map_err(|_| "TCP port must be between 0 and 65535")?;
            let listener = TcpListener::bind(("127.0.0.1", port))?;
            Ok(Value::TcpListener(Arc::new(listener)))
        }
        ("VMpr_TCPServerSocket_accept", Value::TcpListener(listener), []) => {
            let (stream, _) = listener.accept()?;
            Ok(Value::TcpStream(Arc::new(Mutex::new(stream))))
        }
        ("VMpr_TCPStreamSocket_read", Value::TcpStream(stream), []) => {
            let mut stream = stream
                .lock()
                .map_err(|error| format!("TCP stream lock: {error}"))?;
            let mut buffer = [0_u8; 4096];
            let count = stream.read(&mut buffer)?;
            if count == 0 {
                return Ok(Value::Nil);
            }
            let text = String::from_utf8_lossy(&buffer[..count]).into_owned();
            Ok(Value::String(SmalltalkString::new(&text)?))
        }
        ("VMpr_TCPStreamSocket_write", Value::TcpStream(stream), [Value::String(text)]) => {
            let mut stream = stream
                .lock()
                .map_err(|error| format!("TCP stream lock: {error}"))?;
            let text = text.to_rust_string()?;
            stream.write_all(text.as_bytes())?;
            stream.flush()?;
            Ok(receiver.clone())
        }
        ("VMpr_TCPStreamSocket_close", Value::TcpStream(_), []) => Ok(Value::Nil),
        _ => Err(format!("Invalid TCP primitive arguments: {primitive}").into()),
    }
}
