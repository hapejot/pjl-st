use std::error::Error;

use crate::{
    memory::{SmalltalkString, Value},
    vm::execution::Execution,
};

pub(super) fn as_string(
    _: &Execution,
    receiver: Value,
    args: Vec<Value>,
) -> Result<Value, Box<dyn Error + Send + Sync>> {
    let (Value::Character(character), []) = (receiver, args.as_slice()) else {
        return Err("Character asString requires a character and no arguments".into());
    };
    let mut buffer = [0; 4];
    Ok(Value::String(SmalltalkString::new(
        character.encode_utf8(&mut buffer),
    )?))
}

pub(super) fn basic_new(
    _: &Execution,
    receiver: Value,
    args: Vec<Value>,
) -> Result<Value, Box<dyn Error + Send + Sync>> {
    let (Value::Class(_), []) = (receiver, args.as_slice()) else {
        return Err("Character basicNew requires a class and no arguments".into());
    };
    Err("Character instances cannot be created with basicNew".into())
}

pub(super) fn create(
    _: &Execution,
    receiver: Value,
    args: Vec<Value>,
) -> Result<Value, Box<dyn Error + Send + Sync>> {
    let (Value::Class(class), [Value::Integer(code_point)]) = (receiver, args.as_slice()) else {
        return Err("Character value: requires a character code".into());
    };
    if class.name()? != "Character" {
        return Err("Character value: requires Character".into());
    }
    let character = u32::try_from(*code_point)
        .ok()
        .and_then(char::from_u32)
        .ok_or("Character code must be a Unicode scalar value (0 to 1114111, no surrogates)")?;
    Ok(Value::Character(character))
}
