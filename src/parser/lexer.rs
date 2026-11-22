use std::{fmt, ops::Index, rc::Rc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lexeme {
    pub kind: String,
    pub raw: String,
    pub position: Position,
}

pub struct Tokens(Vec<Rc<Lexeme>>);

impl fmt::Display for Tokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut pos = Position { line: 1, column: 1 };
        for l in &self.0 {
            while pos.line < l.position.line {
                writeln!(f)?;
                pos.line += 1;
                pos.column = 1;
            }
            if pos.column < l.position.column {
                write!(f, "{:width$}", "", width = l.position.column - pos.column)?;
            }
            write!(f, "{}", l.raw)?;
            pos.column = l.position.column + l.raw.chars().count();
        }
        Ok(())
    }
}

impl Index<usize> for Tokens {
    type Output = Rc<Lexeme>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl Tokens {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Rc<Lexeme>> {
        self.0.iter()
    }

    pub fn get(&self, index: usize) -> Option<&Rc<Lexeme>> {
        self.0.get(index)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct LexerRules;

pub fn lexer_rules() -> LexerRules {
    LexerRules
}

struct Lexer<'a> {
    source: &'a str,
    offset: usize,
    position: Position,
    tokens: Vec<Rc<Lexeme>>,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            offset: 0,
            position: Position { line: 1, column: 1 },
            tokens: Vec::new(),
        }
    }

    fn remaining(&self) -> &'a str {
        &self.source[self.offset..]
    }

    fn peek(&self) -> Option<char> {
        self.remaining().chars().next()
    }

    fn advance(&mut self, count: usize) -> &'a str {
        let start = self.offset;
        for _ in 0..count {
            let ch = self.peek().expect("advance past end of input");
            self.offset += ch.len_utf8();
            if ch == '\n' {
                self.position.line += 1;
                self.position.column = 1;
            } else {
                self.position.column += 1;
            }
        }
        &self.source[start..self.offset]
    }

    fn emit(&mut self, kind: &str, raw: &str, position: Position) {
        self.tokens.push(Rc::new(Lexeme {
            kind: kind.to_owned(),
            raw: raw.to_owned(),
            position,
        }));
    }

    fn consume_identifier(&mut self, first: char) -> bool {
        if !(first.is_ascii_alphabetic() || first == '_') {
            return false;
        }

        let position = self.position;
        let mut chars = self.remaining().chars();
        let mut count = 0;
        while let Some(ch) = chars.next() {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                count += 1;
            } else {
                break;
            }
        }
        let raw = self.advance(count);

        if self.remaining().starts_with('.') {
            let mut after_dot = self.remaining()[1..].chars();
            let valid_second = after_dot
                .next()
                .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_');
            if valid_second {
                let mut suffix_count = 0;
                while let Some(ch) = after_dot.next() {
                    if ch.is_ascii_alphanumeric() || ch == '_' {
                        suffix_count += 1;
                    } else {
                        break;
                    }
                }
                let suffix = self.advance(1 + 1 + suffix_count);
                let kind = if suffix.ends_with(':') {
                    "KEYWORD"
                } else {
                    "IDENTIFIER"
                };
                self.emit(kind, &format!("{raw}{suffix}"), position);
                return true;
            }
        }

        if self.remaining().starts_with(':') {
            let suffix = self.advance(1);
            self.emit("KEYWORD", &format!("{raw}{suffix}"), position);
        } else {
            self.emit("IDENTIFIER", raw, position);
        }
        true
    }

    fn consume_number(&mut self, first: char) -> bool {
        let negative = first == '-';
        let start = if negative {
            self.remaining().chars().nth(1)
        } else {
            Some(first)
        };
        if !start.is_some_and(|ch| ch.is_ascii_digit()) {
            return false;
        }

        let position = self.position;
        let mut chars = self.remaining().chars();
        let mut count = usize::from(negative);
        if negative {
            chars.next();
        }
        while chars.next().is_some_and(|ch| ch.is_ascii_digit()) {
            count += 1;
        }

        let mut fraction = 0;
        let decimal_start = &self.remaining()[self
            .remaining()
            .char_indices()
            .nth(count)
            .map_or(self.remaining().len(), |(index, _)| index)..];
        if decimal_start.starts_with('.') {
            let decimal_digits = decimal_start[1..]
                .chars()
                .take_while(|ch| ch.is_ascii_digit())
                .count();
            if decimal_digits > 0 {
                fraction = 1 + decimal_digits;
            }
        }
        let raw = self.advance(count + fraction);
        self.emit(if fraction == 0 { "INT" } else { "FLOAT" }, raw, position);
        true
    }

    fn consume_quoted(&mut self, quote: char, kind: &str, skip: bool) -> bool {
        if self.peek() != Some(quote) {
            return false;
        }

        let position = self.position;
        let mut count = 1;
        let mut chars = self.remaining()[quote.len_utf8()..].chars();
        while let Some(ch) = chars.next() {
            count += 1;
            if ch == quote {
                if chars.clone().next() == Some(quote) {
                    chars.next();
                    count += 1;
                } else {
                    let raw = self.advance(count);
                    if !skip {
                        self.emit(kind, raw, position);
                    }
                    return true;
                }
            }
        }

        let rest = self.remaining();
        self.offset = self.source.len();
        self.position.line += rest.matches('\n').count();
        self.position.column += rest.chars().rev().take_while(|ch| *ch != '\n').count();
        self.emit("ERROR", "unterminated quote", position);
        true
    }

    fn consume_pragma(&mut self) -> bool {
        if !self.remaining().starts_with('<') {
            return false;
        }
        let name: String = self.remaining()[1..]
            .chars()
            .take_while(|ch| ch.is_ascii_lowercase())
            .collect();
        if name.is_empty() || !self.remaining()[1 + name.len()..].starts_with(':') {
            return false;
        }

        let position = self.position;
        let mut in_string = false;
        let mut count = 0;
        let mut escaped = false;
        for ch in self.remaining().chars() {
            count += 1;
            if ch == '\'' {
                if in_string && escaped {
                    escaped = false;
                } else if in_string {
                    in_string = false;
                } else {
                    in_string = true;
                }
            } else if in_string && ch == '\\' {
                escaped = true;
            }
            if ch == '>' && !in_string {
                let raw = self.advance(count);
                self.emit("PRAGMA", raw[1..raw.len() - 1].trim(), position);
                return true;
            }
        }
        false
    }

    fn tokenize(mut self) -> Result<Tokens, String> {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.advance(1);
            } else if self.consume_quoted('"', "COMMENT", true)
                || self.consume_quoted('\'', "STRING", false)
                || self.consume_pragma()
                || self.consume_number(ch)
                || self.consume_identifier(ch)
            {
            } else if ch == '#' {
                let position = self.position;
                let mut chars = self.remaining()[1..].chars();
                if let Some(first) = chars.next() {
                    if first.is_ascii_alphabetic() || first == '_' {
                        let count = 1
                            + 1
                            + chars
                                .take_while(|ch| {
                                    ch.is_ascii_alphanumeric() || *ch == '_' || *ch == ':'
                                })
                                .count();
                        let raw = self.advance(count);
                        self.emit("SYMBOL", raw, position);
                        continue;
                    }
                    if is_binary_char(first) {
                        let count = 1 + 1 + usize::from(chars.next().is_some_and(is_binary_char));
                        let raw = self.advance(count);
                        self.emit("SYMBOL", raw, position);
                        continue;
                    }
                }
                self.advance(1);
                self.emit("#", "#", position);
            } else if ch == '$' {
                if self.remaining().chars().nth(1).is_none() {
                    return Err(format!("Missing character after '$' at {}", self.position));
                }
                let position = self.position;
                let raw = self.advance(2);
                self.emit("CHAR", raw, position);
            } else if self.remaining().starts_with(":=") {
                let position = self.position;
                let raw = self.advance(2);
                self.emit("ASSIGN", raw, position);
            } else if self.remaining().starts_with("<-") {
                let position = self.position;
                let raw = self.advance(2);
                self.emit("ASSIGN", raw, position);
            } else if is_binary_char(ch) {
                let position = self.position;
                let count = 1 + usize::from(
                    self.remaining()[ch.len_utf8()..]
                        .chars()
                        .next()
                        .is_some_and(is_binary_char),
                );
                let raw = self.advance(count);
                self.emit("BINARY", raw, position);
            } else {
                let position = self.position;
                let raw = self.advance(1);
                let kind = match raw {
                    ":" => ":",
                    "!" => "END_OF_CHUNK",
                    "." => ".",
                    "[" => "[",
                    "]" => "]",
                    "(" => "(",
                    ")" => ")",
                    "{" => "{",
                    "}" => "}",
                    ";" => "SEMICOLON",
                    "^" => "RETURN",
                    _ => return Err(format!("Unexpected character {raw:?} at {position}")),
                };
                self.emit(kind, raw, position);
            }
        }

        if self.tokens.iter().any(|token| token.kind == "ERROR") {
            return Err("Unterminated quote".to_owned());
        }
        Ok(Tokens(self.tokens))
    }
}

fn is_binary_char(ch: char) -> bool {
    matches!(
        ch,
        '-' | '%'
            | '&'
            | ','
            | '*'
            | '+'
            | '/'
            | '<'
            | '='
            | '>'
            | '?'
            | '@'
            | '\\'
            | '~'
            | '!'
            | '|'
    )
}

pub fn tokenize(
    _rules: &LexerRules,
    src: &str,
) -> Result<Tokens, Box<dyn std::error::Error + Send + Sync>> {
    Lexer::new(src).tokenize().map_err(|error| error.into())
}
