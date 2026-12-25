use std::sync::{Arc, Mutex};

/// A mutable string with one slot per Unicode character.
#[derive(Debug, Clone)]
pub struct SmalltalkString(Arc<Mutex<Vec<char>>>);

impl SmalltalkString {
    pub fn new(value: &str) -> Result<Self, String> {
        let mut characters = Vec::new();
        characters
            .try_reserve_exact(value.chars().count())
            .map_err(|error| format!("Cannot allocate String: {error}"))?;
        characters.extend(value.chars());
        Ok(Self(Arc::new(Mutex::new(characters))))
    }

    pub fn to_rust_string(&self) -> Result<String, String> {
        let characters = self
            .0
            .lock()
            .map_err(|error| format!("String lock: {error}"))?;
        Ok(characters.iter().collect())
    }

    pub(crate) fn with_size(size: usize) -> Result<Self, String> {
        let mut characters = Vec::new();
        characters
            .try_reserve_exact(size)
            .map_err(|error| format!("Cannot allocate String: {error}"))?;
        characters.resize(size, '\0');
        Ok(Self(Arc::new(Mutex::new(characters))))
    }

    pub(crate) fn len(&self) -> Result<usize, String> {
        Ok(self
            .0
            .lock()
            .map_err(|error| format!("String lock: {error}"))?
            .len())
    }

    fn index(index: i64, len: usize) -> Result<usize, String> {
        match index
            .checked_sub(1)
            .and_then(|offset| usize::try_from(offset).ok())
        {
            Some(offset) if offset < len => Ok(offset),
            _ => Err(format!("String index {index} out of bounds (size {len})")),
        }
    }

    pub(crate) fn at(&self, index: i64) -> Result<char, String> {
        let characters = self
            .0
            .lock()
            .map_err(|error| format!("String lock: {error}"))?;
        Ok(characters[Self::index(index, characters.len())?])
    }

    pub(crate) fn at_put(&self, index: i64, character: char) -> Result<(), String> {
        let mut characters = self
            .0
            .lock()
            .map_err(|error| format!("String lock: {error}"))?;
        let index = Self::index(index, characters.len())?;
        characters[index] = character;
        Ok(())
    }

    pub(crate) fn same_identity(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub(crate) fn try_format(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0.try_lock() {
            Ok(characters) => write!(f, "{}", characters.iter().collect::<String>()),
            Err(error) => write!(f, "<String unavailable: {error}>"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SmalltalkString;
    use crate::memory::Value;

    #[test]
    fn poisoned_string_lock_is_reported() {
        let value = SmalltalkString::new("text").unwrap();
        let other = value.clone();
        assert!(
            std::thread::spawn(move || {
                let _guard = other.0.lock().unwrap();
                panic!("poison String lock");
            })
            .join()
            .is_err()
        );
        assert!(value.to_rust_string().unwrap_err().contains("String lock"));
        assert!(value.len().unwrap_err().contains("String lock"));
        assert!(value.at(1).unwrap_err().contains("String lock"));
        assert!(value.at_put(1, 'a').unwrap_err().contains("String lock"));
        assert!(format!("{}", Value::String(value)).contains("String unavailable"));
    }
}
