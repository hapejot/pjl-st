//! Text primitives of String and Symbol, and printing of numbers.

use std::{
    error::Error,
    sync::{Arc, Mutex},
};

use crate::memory::{SmalltalkString, Value};

use super::symbols;

type ResultValue = Result<Value, Box<dyn Error + Send + Sync>>;

pub(super) fn primitive(name: &str, receiver: &Value, args: &[Value]) -> ResultValue {
    match (name, receiver, args) {
        ("VMpr_Text_printNumber", Value::Integer(value), []) => string(&value.to_string()),
        // Debug keeps the fraction of whole numbers: 3.0 instead of 3.
        ("VMpr_Text_printNumber", Value::Float(value), []) => string(&format!("{value:?}")),
        ("VMpr_Text_asLowercase", _, []) => like(receiver, &text(receiver)?.to_lowercase()),
        ("VMpr_Text_asUppercase", _, []) => like(receiver, &text(receiver)?.to_uppercase()),
        ("VMpr_Text_trimSeparators", _, []) => string(text(receiver)?.trim()),
        ("VMpr_Text_includesSubstring", _, [part]) => {
            Ok(Value::Boolean(text(receiver)?.contains(&text(part)?)))
        }
        ("VMpr_Text_substrings", _, []) => strings(text(receiver)?.split_whitespace()),
        ("VMpr_Text_substrings", _, [separators]) => {
            let separators = match separators {
                Value::Character(character) => character.to_string(),
                other => text(other)?,
            };
            strings(
                text(receiver)?
                    .split(|character| separators.contains(character))
                    .filter(|part| !part.is_empty()),
            )
        }
        ("VMpr_Text_asNumber", _, []) => number(text(receiver)?.trim()),
        ("VMpr_Text_asInteger", _, []) => integer(text(receiver)?.trim()),
        _ => Err(format!("{name}: invalid receiver or arguments").into()),
    }
}

fn text(value: &Value) -> Result<String, Box<dyn Error + Send + Sync>> {
    match value {
        Value::String(value) => Ok(value.to_rust_string()?),
        Value::Symbol(value) => Ok(symbols::text(value)?.to_owned()),
        _ => Err("requires a string or symbol".into()),
    }
}

fn string(value: &str) -> ResultValue {
    Ok(Value::String(SmalltalkString::new(value)?))
}

/// A string or symbol, depending on the receiver.
fn like(receiver: &Value, value: &str) -> ResultValue {
    let value = string(value)?;
    match receiver {
        Value::Symbol(_) => symbols::intern_value(value),
        _ => Ok(value),
    }
}

fn strings<'a>(parts: impl Iterator<Item = &'a str>) -> ResultValue {
    let parts = parts.map(string).collect::<Result<Vec<_>, _>>()?;
    Ok(Value::Array(Arc::new(Mutex::new(parts))))
}

/// The integer, or nil if the text is not one.
fn integer(text: &str) -> ResultValue {
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Ok(Value::Nil);
    }
    text.parse()
        .map(Value::Integer)
        .map_err(|_| format!("Integer out of range: {text}").into())
}

/// The integer or float, or nil if the text is not a number.
fn number(text: &str) -> ResultValue {
    let unsigned = text.strip_prefix(['-', '+']).unwrap_or(text);
    let Some((whole, fraction)) = unsigned.split_once('.') else {
        return integer(text);
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(whole) || !digits(fraction) {
        return Ok(Value::Nil);
    }
    Ok(Value::Float(text.parse()?))
}
