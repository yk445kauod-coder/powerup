//! Small, dependency-free PDF reader tailored to positioned text tables.

use std::collections::BTreeMap;
use std::io::Read;

type EncryptionInfo = (Value, Vec<u8>, Option<u32>);
const MAX_STREAM: usize = 100_000_000;

use crate::security::{self, Config as SecurityConfig, SecurityHandler};

pub type Dict = BTreeMap<String, Value>;

#[derive(Clone, Debug)]
pub enum Value {
    Null,
    #[allow(dead_code)]
    Bool(bool),
    Int(i64),
    Real(f64),
    Name(String),
    Str(Vec<u8>),
    Array(Vec<Value>),
    Dict(Dict),
    Ref(u32),
    Stream(Stream),
}

#[derive(Clone, Debug)]
pub struct Stream {
    pub dict: Dict,
    pub data: Vec<u8>,
}

impl Value {
    pub(crate) fn as_dict(&self) -> Option<&Dict> {
        match self {
            Self::Dict(dict) | Self::Stream(Stream { dict, .. }) => Some(dict),
            _ => None,
        }
    }

    pub(crate) fn as_array(&self) -> Option<&[Value]> {
        match self {
            Self::Array(values) => Some(values),
            _ => None,
        }
    }

    pub(crate) fn as_name(&self) -> Option<&str> {
        match self {
            Self::Name(name) => Some(name),
            _ => None,
        }
    }

    pub(crate) fn as_number(&self) -> Option<f64> {
        match self {
            Self::Int(value) => Some(*value as f64),
            Self::Real(value) => Some(*value),
            _ => None,
        }
    }

    pub(crate) fn as_int(&self) -> Option<i64> {
        match self {
            Self::Int(value) => Some(*value),
            Self::Real(value) if value.fract() == 0.0 => Some(*value as i64),
            _ => None,
        }
    }

    pub(crate) fn as_stream(&self) -> Option<&Stream> {
        match self {
            Self::Stream(stream) => Some(stream),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct PdfError(pub String);

impl std::fmt::Display for PdfError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for PdfError {}

type Result<T> = std::result::Result<T, PdfError>;

fn err(message: impl Into<String>) -> PdfError {
    PdfError(message.into())
}

#[derive(Clone, Debug)]
enum Token {
    Int(i64),
    Real(f64),
    Name(String),
    Str(Vec<u8>),
    ArrayStart,
    ArrayEnd,
    DictStart,
    DictEnd,
    Word(String),
    Bool(bool),
    Null,
}

struct Lexer<'a> {
    input: &'a [u8],
    position: usize,
}

impl<'a> Lexer<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self { input, position: 0 }
    }

    fn at_end(&self) -> bool {
        self.position >= self.input.len()
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.position).copied()
    }

    fn skip_space(&mut self) {
        while let Some(byte) = self.peek() {
            if byte.is_ascii_whitespace() || byte == 0 {
                self.position += 1;
            } else if byte == b'%' {
                while let Some(value) = self.peek() {
                    self.position += 1;
                    if value == b'\n' || value == b'\r' {
                        break;
                    }
                }
            } else {
                break;
            }
        }
    }

    fn next(&mut self) -> Result<Option<Token>> {
        self.skip_space();
        let Some(byte) = self.peek() else {
            return Ok(None);
        };
        match byte {
            b'[' => {
                self.position += 1;
                Ok(Some(Token::ArrayStart))
            }
            b']' => {
                self.position += 1;
                Ok(Some(Token::ArrayEnd))
            }
            b'<' if self.input.get(self.position + 1) == Some(&b'<') => {
                self.position += 2;
                Ok(Some(Token::DictStart))
            }
            b'>' if self.input.get(self.position + 1) == Some(&b'>') => {
                self.position += 2;
                Ok(Some(Token::DictEnd))
            }
            b'<' => self.hex_string(),
            b'(' => self.literal_string(),
            b'/' => self.name(),
            b'+' | b'-' | b'.' | b'0'..=b'9' => self.number(),
            _ => self.word(),
        }
    }

    fn hex_string(&mut self) -> Result<Option<Token>> {
        self.position += 1;
        let start = self.position;
        while let Some(byte) = self.peek() {
            if byte == b'>' {
                break;
            }
            self.position += 1;
        }
        if self.at_end() {
            return Err(err("unterminated hexadecimal string"));
        }
        let raw = &self.input[start..self.position];
        self.position += 1;
        let mut digits = Vec::new();
        for byte in raw {
            if byte.is_ascii_hexdigit() {
                digits.push(*byte);
            } else if !byte.is_ascii_whitespace() {
                return Err(err("invalid hexadecimal string"));
            }
        }
        if digits.len() % 2 == 1 {
            digits.push(b'0');
        }
        let mut bytes = Vec::with_capacity(digits.len() / 2);
        for pair in digits.chunks(2) {
            if pair.len() != 2 {
                continue;
            }
            let high = hex_value(pair[0]).ok_or_else(|| err("invalid hexadecimal string"))?;
            let low = hex_value(pair[1]).ok_or_else(|| err("invalid hexadecimal string"))?;
            bytes.push((high << 4) | low);
        }
        Ok(Some(Token::Str(bytes)))
    }

    fn literal_string(&mut self) -> Result<Option<Token>> {
        self.position += 1;
        let mut bytes = Vec::new();
        let mut depth = 1usize;
        while let Some(byte) = self.peek() {
            self.position += 1;
            match byte {
                b'\\' => {
                    let Some(escaped) = self.peek() else {
                        return Err(err("unterminated string escape"));
                    };
                    self.position += 1;
                    match escaped {
                        b'n' => bytes.push(b'\n'),
                        b'r' => bytes.push(b'\r'),
                        b't' => bytes.push(b'\t'),
                        b'b' => bytes.push(8),
                        b'f' => bytes.push(12),
                        b'(' | b')' | b'\\' => bytes.push(escaped),
                        b'\r' => {
                            if self.peek() == Some(b'\n') {
                                self.position += 1;
                            }
                        }
                        b'\n' => {}
                        b'0'..=b'7' => {
                            let mut value = u16::from(escaped - b'0');
                            for _ in 0..2 {
                                if let Some(next) = self.peek()
                                    && (b'0'..=b'7').contains(&next)
                                {
                                    value = value * 8 + u16::from(next - b'0');
                                    self.position += 1;
                                }
                            }
                            bytes.push(value as u8);
                        }
                        other => bytes.push(other),
                    }
                }
                b'(' => {
                    depth += 1;
                    bytes.push(byte);
                }
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(Some(Token::Str(bytes)));
                    }
                    bytes.push(byte);
                }
                other => bytes.push(other),
            }
        }
        Err(err("unterminated literal string"))
    }

    fn name(&mut self) -> Result<Option<Token>> {
        self.position += 1;
        let mut name = Vec::new();
        while let Some(byte) = self.peek() {
            if is_delimiter(byte) {
                break;
            }
            self.position += 1;
            if byte == b'#'
                && self.position + 1 < self.input.len()
                && self.input[self.position].is_ascii_hexdigit()
                && self.input[self.position + 1].is_ascii_hexdigit()
            {
                let high = hex_value(self.input[self.position])
                    .ok_or_else(|| err("invalid name escape"))?;
                let low = hex_value(self.input[self.position + 1])
                    .ok_or_else(|| err("invalid name escape"))?;
                self.position += 2;
                name.push((high << 4) | low);
            } else {
                name.push(byte);
            }
        }
        Ok(Some(Token::Name(
            String::from_utf8_lossy(&name).into_owned(),
        )))
    }

    fn number(&mut self) -> Result<Option<Token>> {
        let start = self.position;
        if matches!(self.peek(), Some(b'+' | b'-')) {
            self.position += 1;
        }
        let mut dot = false;
        while let Some(byte) = self.peek() {
            if byte.is_ascii_digit() {
                self.position += 1;
            } else if byte == b'.' && !dot {
                dot = true;
                self.position += 1;
            } else {
                break;
            }
        }
        let raw = std::str::from_utf8(&self.input[start..self.position])
            .map_err(|_| err("invalid number"))?;
        if dot {
            let value = raw.parse::<f64>().map_err(|_| err("invalid number"))?;
            Ok(Some(Token::Real(value)))
        } else {
            let value = raw.parse::<i64>().map_err(|_| err("invalid number"))?;
            Ok(Some(Token::Int(value)))
        }
    }

    fn word(&mut self) -> Result<Option<Token>> {
        let start = self.position;
        while let Some(byte) = self.peek() {
            if is_delimiter(byte) {
                break;
            }
            self.position += 1;
        }
        if start == self.position {
            self.position += 1;
            return Err(err("unexpected byte in PDF"));
        }
        let word = String::from_utf8_lossy(&self.input[start..self.position]).into_owned();
        let token = match word.as_str() {
            "true" => Token::Bool(true),
            "false" => Token::Bool(false),
            "null" => Token::Null,
            _ => Token::Word(word),
        };
        Ok(Some(token))
    }
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn is_delimiter(byte: u8) -> bool {
    byte.is_ascii_whitespace()
        || matches!(
            byte,
            b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
        )
}

struct Parser<'a> {
    lexer: Lexer<'a>,
}

impl<'a> Parser<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self {
            lexer: Lexer::new(input),
        }
    }

    fn position(&self) -> usize {
        self.lexer.position
    }

    fn set_position(&mut self, position: usize) {
        self.lexer.position = position;
    }

    fn value(&mut self) -> Result<Value> {
        let Some(token) = self.lexer.next()? else {
            return Err(err("unexpected end of PDF object"));
        };
        self.value_from(token)
    }

    fn value_from(&mut self, token: Token) -> Result<Value> {
        match token {
            Token::Int(number) => {
                let saved = self.position();
                if let Ok(Some(Token::Int(generation))) = self.lexer.next()
                    && let Ok(Some(Token::Word(word))) = self.lexer.next()
                    && word == "R"
                    && number >= 0
                    && generation >= 0
                {
                    return Ok(Value::Ref(number as u32));
                }
                self.set_position(saved);
                Ok(Value::Int(number))
            }
            Token::Real(value) => Ok(Value::Real(value)),
            Token::Name(name) => Ok(Value::Name(name)),
            Token::Str(bytes) => Ok(Value::Str(bytes)),
            Token::Bool(value) => Ok(Value::Bool(value)),
            Token::Null => Ok(Value::Null),
            Token::ArrayStart => {
                let mut values = Vec::new();
                loop {
                    let Some(token) = self.lexer.next()? else {
                        return Err(err("unterminated array"));
                    };
                    if matches!(token, Token::ArrayEnd) {
                        break;
                    }
                    values.push(self.value_from(token)?);
                }
                Ok(Value::Array(values))
            }
            Token::DictStart => {
                let mut dict = Dict::new();
                loop {
                    let Some(token) = self.lexer.next()? else {
                        return Err(err("unterminated dictionary"));
                    };
                    if matches!(token, Token::DictEnd) {
                        break;
                    }
                    let Token::Name(key) = token else {
                        return Err(err("dictionary key is not a name"));
                    };
                    dict.insert(key, self.value()?);
                }
                Ok(Value::Dict(dict))
            }
            Token::ArrayEnd | Token::DictEnd => Err(err("unexpected closing delimiter")),
            Token::Word(word) => Err(err(format!("unexpected keyword `{word}`"))),
        }
    }
}

pub struct PdfDocument {
    objects: BTreeMap<u32, Value>,
    generations: BTreeMap<u32, u16>,
    security: Option<SecurityHandler>,
}

impl PdfDocument {
    fn new(bytes: &[u8], password: &[u8]) -> Result<Self> {
        let mut document = Self {
            objects: BTreeMap::new(),
            generations: BTreeMap::new(),
            security: None,
        };
        document.load_objects(bytes);
        if let Some((encrypt, id, encrypt_object)) = document.find_encryption(bytes)? {
            let value = document.resolve(&encrypt);
            let Some(dict) = value.as_dict() else {
                return Err(err("PDF encryption dictionary is not a dictionary"));
            };
            let config = document.security_config(dict, id)?;
            let handler = SecurityHandler::open(&config, password).map_err(err)?;
            document.decrypt_objects(&handler, encrypt_object)?;
            document.security = Some(handler);
        }
        document.expand_object_streams()?;
        Ok(document)
    }

    fn load_objects(&mut self, bytes: &[u8]) {
        let mut position = 0;
        while position < bytes.len() {
            let Some((number, generation, start)) = find_object_header(bytes, position) else {
                break;
            };
            let mut parser = Parser::new(&bytes[start..]);
            let value = match parser.value() {
                Ok(value) => value,
                Err(_) => {
                    position = start;
                    continue;
                }
            };
            let mut value = value;
            if let Value::Dict(_) = value
                && starts_with_word(&bytes[start + parser.position()..], b"stream")
            {
                let data_start = after_stream_keyword(&bytes[start + parser.position()..])
                    .map(|offset| start + parser.position() + offset);
                if let Some(data_start) = data_start {
                    let end = find_stream_end(bytes, data_start);
                    let data = trim_stream_end(&bytes[data_start..end]);
                    let dict = match value {
                        Value::Dict(dict) => dict,
                        _ => Dict::new(),
                    };
                    value = Value::Stream(Stream {
                        dict,
                        data: data.to_vec(),
                    });
                }
            }
            self.objects.insert(number, value);
            self.generations
                .insert(number, generation.min(u16::MAX as u32) as u16);
            position = find_word(bytes, start, b"endobj")
                .map(|offset| offset + b"endobj".len())
                .unwrap_or(start + 1);
        }
    }

    fn find_encryption(&self, bytes: &[u8]) -> Result<Option<EncryptionInfo>> {
        let mut candidates: Vec<Dict> = Vec::new();
        let mut position = 0;
        while let Some(start) = find_word(bytes, position, b"trailer") {
            let after = start + b"trailer".len();
            if after < bytes.len() {
                let mut parser = Parser::new(&bytes[after..]);
                if let Ok(Value::Dict(dict)) = parser.value() {
                    candidates.push(dict);
                }
            }
            position = after;
            if position >= bytes.len() {
                break;
            }
        }
        for value in self.objects.values() {
            if let Some(dict) = value.as_dict()
                && dict.get("Type").and_then(Value::as_name) == Some("XRef")
            {
                candidates.push(dict.clone());
            }
        }
        let mut fallback = None;
        for dict in candidates {
            let Some(encrypt) = dict.get("Encrypt").cloned() else {
                continue;
            };
            let id = match dict.get("ID").map(|value| self.resolve(value)) {
                Some(Value::Array(values)) => values
                    .into_iter()
                    .find_map(|value| match self.resolve(&value) {
                        Value::Str(bytes) => Some(bytes),
                        _ => None,
                    })
                    .unwrap_or_default(),
                Some(Value::Str(bytes)) => bytes,
                _ => Vec::new(),
            };
            let object = match encrypt {
                Value::Ref(number) => Some(number),
                _ => None,
            };
            let candidate = (encrypt, id, object);
            if candidate.1.is_empty() {
                fallback.get_or_insert(candidate);
            } else {
                return Ok(Some(candidate));
            }
        }
        Ok(fallback)
    }

    fn security_config(&self, dict: &Dict, id: Vec<u8>) -> Result<SecurityConfig> {
        let revision = self
            .get(dict, "R")
            .and_then(|value| value.as_int())
            .ok_or_else(|| err("PDF encryption dictionary has no /R revision"))?;
        if !(2..=6).contains(&revision) {
            return Err(err(format!(
                "unsupported PDF encryption revision {revision}"
            )));
        }
        let revision = revision as u8;
        let version = self
            .get(dict, "V")
            .and_then(|value| value.as_int())
            .unwrap_or(0);
        let owner = self
            .get(dict, "O")
            .and_then(|value| match value {
                Value::Str(bytes) => Some(bytes),
                _ => None,
            })
            .ok_or_else(|| err("PDF encryption dictionary has no /O owner entry"))?;
        let user = self
            .get(dict, "U")
            .and_then(|value| match value {
                Value::Str(bytes) => Some(bytes),
                _ => None,
            })
            .ok_or_else(|| err("PDF encryption dictionary has no /U user entry"))?;
        let encrypted_key = if revision >= 5 {
            self.get(dict, "UE")
                .and_then(|value| match value {
                    Value::Str(bytes) => Some(bytes),
                    _ => None,
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let owner_encrypted_key = if revision >= 5 {
            self.get(dict, "OE")
                .and_then(|value| match value {
                    Value::Str(bytes) => Some(bytes),
                    _ => None,
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let permissions = self
            .get(dict, "P")
            .and_then(|value| value.as_int())
            .unwrap_or(0) as i32;
        let encrypt_metadata = self
            .get(dict, "EncryptMetadata")
            .and_then(|value| match value {
                Value::Bool(value) => Some(value),
                _ => None,
            })
            .unwrap_or(true);
        let method = if revision >= 5 {
            security::Method::Aes256
        } else if version >= 4 {
            self.crypt_method(dict)?
        } else {
            security::Method::Rc4
        };
        let key_len = if revision == 2 {
            5
        } else if revision >= 5 {
            32
        } else {
            (self
                .get(dict, "Length")
                .and_then(|value| value.as_int())
                .unwrap_or(128)
                / 8)
            .clamp(5, 16) as usize
        };
        Ok(SecurityConfig {
            revision,
            key_len,
            method,
            encrypt_metadata,
            owner,
            user,
            encrypted_key,
            owner_encrypted_key,
            permissions,
            id,
        })
    }

    fn crypt_method(&self, dict: &Dict) -> Result<security::Method> {
        let filter = self
            .get(dict, "StmF")
            .or_else(|| self.get(dict, "StrF"))
            .and_then(|value| match value {
                Value::Name(name) => Some(name),
                _ => None,
            })
            .unwrap_or_else(|| "Identity".to_owned());
        if filter == "Identity" {
            return Ok(security::Method::Identity);
        }
        let Some(crypt_filters) = self.get_dict(dict, "CF") else {
            return Ok(security::Method::Rc4);
        };
        let Some(filter_dict) = self.get_dict(&crypt_filters, &filter) else {
            return Err(err(format!(
                "PDF encryption references missing crypt filter `{filter}`"
            )));
        };
        let method = self
            .get(&filter_dict, "CFM")
            .and_then(|value| match value {
                Value::Name(name) => Some(name),
                _ => None,
            })
            .unwrap_or_else(|| "V2".to_owned());
        match method.as_str() {
            "AESV2" => Ok(security::Method::Aes128),
            "AESV3" => Ok(security::Method::Aes256),
            "V2" | "None" => Ok(security::Method::Rc4),
            _ => Err(err(format!(
                "unsupported PDF crypt filter method `{method}`"
            ))),
        }
    }

    fn decrypt_objects(
        &mut self,
        handler: &SecurityHandler,
        encrypt_object: Option<u32>,
    ) -> Result<()> {
        for (number, value) in &mut self.objects {
            if Some(*number) == encrypt_object {
                continue;
            }
            let kind = value
                .as_dict()
                .and_then(|dict| dict.get("Type"))
                .and_then(Value::as_name);
            if matches!(kind, Some("XRef" | "Metadata")) {
                continue;
            }
            let generation = self.generations.get(number).copied().unwrap_or(0);
            *value = decrypt_value(value.clone(), *number, generation, handler)?;
        }
        Ok(())
    }

    fn expand_object_streams(&mut self) -> Result<()> {
        let streams: Vec<Stream> = self
            .objects
            .values()
            .filter_map(|value| {
                let stream = value.as_stream()?;
                if stream.dict.get("Type").and_then(Value::as_name) == Some("ObjStm") {
                    Some(stream.clone())
                } else {
                    None
                }
            })
            .collect();
        for stream in streams {
            let data = decode_stream(&stream)?;
            let count = stream
                .dict
                .get("N")
                .and_then(Value::as_int)
                .unwrap_or(0)
                .max(0) as usize;
            let first = stream
                .dict
                .get("First")
                .and_then(Value::as_int)
                .unwrap_or(0)
                .max(0) as usize;
            if first > data.len() {
                continue;
            }
            let mut header = Parser::new(&data[..first]);
            for _ in 0..count {
                let Ok(Some(Token::Int(number))) = header.lexer.next() else {
                    break;
                };
                let Ok(Some(Token::Int(offset))) = header.lexer.next() else {
                    break;
                };
                if number < 0 || offset < 0 {
                    continue;
                }
                let start = first + offset as usize;
                if start >= data.len() {
                    continue;
                }
                let mut parser = Parser::new(&data[start..]);
                if let Ok(value) = parser.value() {
                    self.objects.entry(number as u32).or_insert(value);
                }
            }
        }
        Ok(())
    }

    pub fn resolve(&self, value: &Value) -> Value {
        let mut current = value.clone();
        let mut depth = 0;
        while let Value::Ref(number) = current {
            if depth > 32 {
                return Value::Null;
            }
            let Some(next) = self.objects.get(&number) else {
                return Value::Null;
            };
            current = next.clone();
            depth += 1;
        }
        current
    }

    fn get(&self, dict: &Dict, key: &str) -> Option<Value> {
        dict.get(key).map(|value| self.resolve(value))
    }

    fn get_dict(&self, dict: &Dict, key: &str) -> Option<Dict> {
        self.get(dict, key)
            .and_then(|value| value.as_dict().cloned())
    }

    fn page_images(
        &self,
        page: &Dict,
        resources: &Dict,
        content: &[u8],
    ) -> (Vec<crate::image::PlacedImage>, Vec<String>) {
        let Some(xobjects) = self.get_dict(resources, "XObject") else {
            return (Vec::new(), Vec::new());
        };
        let mut images = Vec::new();
        let mut errors = Vec::new();
        let mut operands: Vec<Value> = Vec::new();
        let mut parser = Parser::new(content);
        let mut ctm = Matrix::IDENTITY;
        let mut saved: Vec<Matrix> = Vec::new();
        while let Ok(Some(token)) = parser.lexer.next() {
            match token {
                Token::ArrayStart => {
                    let mut values = Vec::new();
                    while let Ok(Some(inner)) = parser.lexer.next() {
                        if matches!(inner, Token::ArrayEnd) {
                            break;
                        }
                        if let Ok(value) = parser.value_from(inner) {
                            values.push(value);
                        }
                    }
                    operands.push(Value::Array(values));
                }
                Token::DictStart => {
                    let _ = parser.value_from(Token::DictStart);
                }
                Token::Word(operator) => {
                    match operator.as_str() {
                        "q" => saved.push(ctm),
                        "Q" => {
                            if let Some(saved) = saved.pop() {
                                ctm = saved;
                            }
                        }
                        "cm" if operands.len() >= 6 => {
                            let number = |index: usize| operands[index].as_number().unwrap_or(0.0);
                            ctm = ctm.multiply(Matrix {
                                a: number(0),
                                b: number(1),
                                c: number(2),
                                d: number(3),
                                e: number(4),
                                f: number(5),
                            });
                        }
                        "Do" => {
                            if let Some(Value::Name(name)) = operands.last()
                                && let Some(reference) = xobjects.get(name)
                            {
                                let value = self.resolve(reference);
                                if let Some(stream) = value.as_stream()
                                    && stream.dict.get("Subtype").and_then(Value::as_name)
                                        == Some("Image")
                                {
                                    let points = [
                                        ctm.apply(0.0, 0.0),
                                        ctm.apply(1.0, 0.0),
                                        ctm.apply(1.0, 1.0),
                                        ctm.apply(0.0, 1.0),
                                    ];
                                    let min_x = points
                                        .iter()
                                        .map(|point| point.0)
                                        .fold(f64::INFINITY, f64::min);
                                    let max_x = points
                                        .iter()
                                        .map(|point| point.0)
                                        .fold(f64::NEG_INFINITY, f64::max);
                                    let min_y = points
                                        .iter()
                                        .map(|point| point.1)
                                        .fold(f64::INFINITY, f64::min);
                                    let max_y = points
                                        .iter()
                                        .map(|point| point.1)
                                        .fold(f64::NEG_INFINITY, f64::max);
                                    if max_x > min_x && max_y > min_y {
                                        match crate::image::decode(stream, |value| {
                                            self.resolve(value)
                                        }) {
                                            Ok(gray) => images.push(crate::image::PlacedImage {
                                                gray,
                                                x: min_x,
                                                y: min_y,
                                                width: max_x - min_x,
                                                height: max_y - min_y,
                                            }),
                                            Err(error) => errors.push(format!("{name}: {error}")),
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                    operands.clear();
                }
                other => {
                    if let Ok(value) = parser.value_from(other) {
                        operands.push(value);
                    }
                }
            }
        }
        let _ = page;
        (images, errors)
    }

    fn fallback_images(
        &self,
        page: &Dict,
        resources: &Dict,
    ) -> (Vec<crate::image::PlacedImage>, Vec<String>) {
        let Some(xobjects) = self.get_dict(resources, "XObject") else {
            return (Vec::new(), Vec::new());
        };
        let media = self
            .get(page, "MediaBox")
            .and_then(|value| match value {
                Value::Array(items) => Some(items),
                _ => None,
            })
            .map(|items| {
                let number = |index: usize| {
                    items
                        .get(index)
                        .and_then(|value| self.resolve(value).as_number())
                        .unwrap_or(0.0)
                };
                let llx = number(0);
                let lly = number(1);
                let urx = number(2);
                let ury = number(3);
                (llx, lly, (urx - llx).max(1.0), (ury - lly).max(1.0))
            })
            .unwrap_or((0.0, 0.0, 612.0, 792.0));
        let mut errors = Vec::new();
        for (name, reference) in xobjects {
            let value = self.resolve(&reference);
            let Some(stream) = value.as_stream() else {
                continue;
            };
            if stream.dict.get("Subtype").and_then(Value::as_name) != Some("Image") {
                continue;
            }
            match crate::image::decode(stream, |value| self.resolve(value)) {
                Ok(gray) => {
                    return (
                        vec![crate::image::PlacedImage {
                            gray,
                            x: media.0,
                            y: media.1,
                            width: media.2,
                            height: media.3,
                        }],
                        errors,
                    );
                }
                Err(error) => errors.push(format!("{name}: {error}")),
            }
        }
        (Vec::new(), errors)
    }

    fn image_count(&self, resources: &Dict) -> usize {
        let Some(xobjects) = self.get_dict(resources, "XObject") else {
            return 0;
        };
        xobjects
            .values()
            .filter(|value| {
                self.resolve(value)
                    .as_dict()
                    .and_then(|dict| dict.get("Subtype"))
                    .and_then(Value::as_name)
                    == Some("Image")
            })
            .count()
    }

    fn pages(&self) -> Vec<PageInfo> {
        let mut pages = Vec::new();
        let mut root = None;
        for value in self.objects.values() {
            let value = self.resolve(value);
            if let Some(dict) = value.as_dict()
                && dict.get("Type").and_then(Value::as_name) == Some("Catalog")
                && let Some(pages_ref) = dict.get("Pages")
            {
                root = Some(self.resolve(pages_ref));
                break;
            }
        }
        if let Some(root) = root {
            self.walk_pages(&root, &Dict::new(), &mut pages, 0);
        } else {
            for value in self.objects.values() {
                let value = self.resolve(value);
                if let Some(dict) = value.as_dict()
                    && dict.get("Type").and_then(Value::as_name) == Some("Page")
                {
                    pages.push(PageInfo {
                        dict: dict.clone(),
                        resources: self.get_dict(dict, "Resources").unwrap_or_default(),
                    });
                }
            }
        }
        pages
    }

    fn walk_pages(&self, node: &Value, inherited: &Dict, pages: &mut Vec<PageInfo>, depth: usize) {
        if depth > 64 {
            return;
        }
        let Some(dict) = node.as_dict() else {
            return;
        };
        let resources = self
            .get_dict(dict, "Resources")
            .unwrap_or_else(|| inherited.clone());
        let kind = dict.get("Type").and_then(Value::as_name);
        if kind == Some("Page") {
            pages.push(PageInfo {
                dict: dict.clone(),
                resources,
            });
            return;
        }
        if let Some(kids) = self
            .get(dict, "Kids")
            .and_then(|value| value.as_array().map(ToOwned::to_owned))
        {
            for kid in kids {
                let kid = self.resolve(&kid);
                self.walk_pages(&kid, &resources, pages, depth + 1);
            }
        }
    }

    fn page_content(&self, page: &Dict) -> Vec<u8> {
        let Some(contents) = self.get(page, "Contents") else {
            return Vec::new();
        };
        let references = match contents {
            Value::Array(values) => values,
            other => vec![other],
        };
        let mut chunks = Vec::new();
        for reference in references {
            let value = self.resolve(&reference);
            if let Some(stream) = value.as_stream()
                && let Ok(data) = decode_stream(stream)
            {
                chunks.push(data);
            }
        }
        let mut joined = Vec::new();
        for (index, chunk) in chunks.into_iter().enumerate() {
            if index > 0 {
                joined.push(b'\n');
            }
            joined.extend_from_slice(&chunk);
        }
        joined
    }

    fn fonts(&self, resources: &Dict) -> BTreeMap<String, FontInfo> {
        let mut fonts = BTreeMap::new();
        let Some(font_dict) = self.get_dict(resources, "Font") else {
            return fonts;
        };
        for (name, reference) in font_dict {
            let value = self.resolve(&reference);
            let Some(dict) = value.as_dict() else {
                continue;
            };
            let subtype = dict.get("Subtype").and_then(Value::as_name);
            let cmap = self
                .get(dict, "ToUnicode")
                .and_then(|value| value.as_stream().cloned())
                .and_then(|stream| decode_stream(&stream).ok())
                .map(|data| parse_cmap(&data));
            fonts.insert(
                name,
                FontInfo {
                    cmap,
                    two_byte: subtype == Some("Type0"),
                },
            );
        }
        fonts
    }
}

pub struct PageInfo {
    dict: Dict,
    resources: Dict,
}

#[derive(Clone)]
struct FontInfo {
    cmap: Option<BTreeMap<Vec<u8>, String>>,
    two_byte: bool,
}

#[derive(Debug)]
pub struct Page {
    pub number: usize,
    pub fragments: Vec<Fragment>,
    pub rules: Vec<Rule>,
    pub image_count: usize,
    pub images: Vec<crate::image::PlacedImage>,
    pub image_errors: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Clone, Copy)]
struct Matrix {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
}

impl Matrix {
    const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        e: 0.0,
        f: 0.0,
    };

    fn multiply(self, other: Self) -> Self {
        Self {
            a: self.a * other.a + self.c * other.b,
            b: self.b * other.a + self.d * other.b,
            c: self.a * other.c + self.c * other.d,
            d: self.b * other.c + self.d * other.d,
            e: self.a * other.e + self.c * other.f + self.e,
            f: self.b * other.e + self.d * other.f + self.f,
        }
    }

    fn apply(self, x: f64, y: f64) -> (f64, f64) {
        (
            self.a * x + self.c * y + self.e,
            self.b * x + self.d * y + self.f,
        )
    }
}

#[derive(Clone, Debug)]
pub struct Fragment {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub size: f64,
}

pub fn parse_pdf(bytes: &[u8], page_number: usize, password: &str) -> Result<Vec<Page>> {
    if !bytes.starts_with(b"%PDF") {
        return Err(err("input is not a PDF file"));
    }
    let document = PdfDocument::new(bytes, password.as_bytes())?;
    let pages = document.pages();
    if pages.is_empty() {
        return Err(err("PDF has no readable pages"));
    }
    if page_number > pages.len() && page_number != 0 {
        return Err(err(format!(
            "page {page_number} does not exist; this PDF has {} page(s)",
            pages.len()
        )));
    }
    let selected: Vec<(usize, &PageInfo)> = if page_number == 0 {
        pages
            .iter()
            .enumerate()
            .map(|(index, page)| (index + 1, page))
            .collect()
    } else {
        vec![(page_number, &pages[page_number - 1])]
    };
    let mut result = Vec::new();
    for (number, page) in selected {
        let content = document.page_content(&page.dict);
        let fragments = if content.is_empty() {
            Vec::new()
        } else {
            extract_fragments(&content, &document.fonts(&page.resources))
        };
        let rules = extract_rules(&content);
        let mut image_result = document.page_images(&page.dict, &page.resources, &content);
        if image_result.0.is_empty()
            && image_result.1.is_empty()
            && document.image_count(&page.resources) > 0
        {
            image_result = document.fallback_images(&page.dict, &page.resources);
        }
        result.push(Page {
            number,
            fragments,
            rules,
            image_count: document.image_count(&page.resources),
            images: image_result.0,
            image_errors: image_result.1,
        });
    }
    Ok(result)
}

fn decrypt_value(
    value: Value,
    object: u32,
    generation: u16,
    handler: &SecurityHandler,
) -> Result<Value> {
    Ok(match value {
        Value::Str(bytes) => Value::Str(
            handler
                .decrypt_string(object, generation, &bytes)
                .map_err(err)?,
        ),
        Value::Array(values) => Value::Array(
            values
                .into_iter()
                .map(|value| decrypt_value(value, object, generation, handler))
                .collect::<Result<Vec<_>>>()?,
        ),
        Value::Dict(dict) => Value::Dict(decrypt_dict(dict, object, generation, handler)?),
        Value::Stream(mut stream) => {
            stream.data = handler
                .decrypt_stream(object, generation, &stream.data)
                .map_err(err)?;
            stream.dict = decrypt_dict(stream.dict, object, generation, handler)?;
            Value::Stream(stream)
        }
        other => other,
    })
}

fn decrypt_dict(
    dict: Dict,
    object: u32,
    generation: u16,
    handler: &SecurityHandler,
) -> Result<Dict> {
    dict.into_iter()
        .map(|(key, value)| {
            decrypt_value(value, object, generation, handler).map(|value| (key, value))
        })
        .collect()
}

fn find_object_header(bytes: &[u8], start: usize) -> Option<(u32, u32, usize)> {
    let mut position = start;
    while position < bytes.len() {
        if !bytes[position].is_ascii_digit() {
            position += 1;
            continue;
        }
        let header_start = position;
        let mut parser = Parser::new(&bytes[position..]);
        let Some(Token::Int(number)) = parser.lexer.next().ok()? else {
            position += 1;
            continue;
        };
        let Some(Token::Int(generation)) = parser.lexer.next().ok()? else {
            position += 1;
            continue;
        };
        let Some(Token::Word(word)) = parser.lexer.next().ok()? else {
            position += 1;
            continue;
        };
        if word == "obj" && number >= 0 && generation >= 0 {
            return Some((
                number as u32,
                generation as u32,
                header_start + parser.position(),
            ));
        }
        position = header_start + 1;
    }
    None
}

fn starts_with_word(bytes: &[u8], word: &[u8]) -> bool {
    let mut index = 0;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    bytes[index..].starts_with(word)
}

fn after_stream_keyword(bytes: &[u8]) -> Option<usize> {
    let mut index = 0;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    if !bytes[index..].starts_with(b"stream") {
        return None;
    }
    index += b"stream".len();
    if bytes.get(index) == Some(&b'\r') {
        index += 1;
    }
    if bytes.get(index) == Some(&b'\n') {
        index += 1;
    }
    Some(index)
}

fn find_stream_end(bytes: &[u8], start: usize) -> usize {
    find_word(bytes, start, b"endstream").unwrap_or(bytes.len())
}

fn trim_stream_end(data: &[u8]) -> &[u8] {
    data.strip_suffix(b"\r\n")
        .or_else(|| data.strip_suffix(b"\n"))
        .or_else(|| data.strip_suffix(b"\r"))
        .unwrap_or(data)
}

fn find_word(bytes: &[u8], start: usize, word: &[u8]) -> Option<usize> {
    bytes[start..]
        .windows(word.len())
        .position(|window| window == word)
        .map(|offset| start + offset)
}

pub(crate) fn decode_stream(stream: &Stream) -> Result<Vec<u8>> {
    let filters: Vec<String> = match stream.dict.get("Filter") {
        Some(Value::Name(name)) => vec![name.clone()],
        Some(Value::Array(values)) => values
            .iter()
            .filter_map(Value::as_name)
            .map(ToOwned::to_owned)
            .collect(),
        _ => Vec::new(),
    };
    let parameters: Vec<Value> = match stream.dict.get("DecodeParms") {
        Some(Value::Array(values)) => values.clone(),
        Some(Value::Dict(_)) => vec![
            stream
                .dict
                .get("DecodeParms")
                .cloned()
                .unwrap_or(Value::Null),
        ],
        _ => Vec::new(),
    };
    let mut data = stream.data.clone();
    for (index, filter) in filters.iter().enumerate() {
        data = decode_filter(&data, filter, parameters.get(index))?;
    }
    Ok(data)
}

pub(crate) fn decode_filter(
    data: &[u8],
    filter: &str,
    parameters: Option<&Value>,
) -> Result<Vec<u8>> {
    match filter {
        "FlateDecode" | "Fl" => inflate(data, parameters),
        "ASCII85Decode" | "A85" => ascii85(data),
        "ASCIIHexDecode" | "AHx" => ascii_hex(data),
        "RunLengthDecode" | "RL" => run_length(data),
        other => Err(err(format!("unsupported PDF stream filter `{other}`"))),
    }
}

fn inflate(data: &[u8], parameters: Option<&Value>) -> Result<Vec<u8>> {
    let mut decoder = flate2::read::ZlibDecoder::new(data).take(MAX_STREAM as u64 + 1);
    let mut output = Vec::new();
    if decoder.read_to_end(&mut output).is_err() {
        let mut fallback = flate2::read::DeflateDecoder::new(data).take(MAX_STREAM as u64 + 1);
        output.clear();
        fallback
            .read_to_end(&mut output)
            .map_err(|_| err("cannot decompress a Flate stream"))?;
    }
    if output.len() > MAX_STREAM {
        return Err(err("Flate stream expands beyond the limit"));
    }
    let predictor = parameters
        .and_then(Value::as_dict)
        .and_then(|dict| dict.get("Predictor"))
        .and_then(Value::as_int)
        .unwrap_or(1);
    if predictor > 1 {
        let colors = parameters
            .and_then(Value::as_dict)
            .and_then(|dict| dict.get("Colors"))
            .and_then(Value::as_int)
            .unwrap_or(1)
            .max(1) as usize;
        let bits = parameters
            .and_then(Value::as_dict)
            .and_then(|dict| dict.get("BitsPerComponent"))
            .and_then(Value::as_int)
            .unwrap_or(8)
            .max(1) as usize;
        let columns = parameters
            .and_then(Value::as_dict)
            .and_then(|dict| dict.get("Columns"))
            .and_then(Value::as_int)
            .unwrap_or(1)
            .max(1) as usize;
        output = png_predictor(&output, colors, bits, columns)?;
    }
    Ok(output)
}

fn png_predictor(data: &[u8], colors: usize, bits: usize, columns: usize) -> Result<Vec<u8>> {
    let bytes_per_pixel = (colors * bits).div_ceil(8);
    let row_bytes = (colors * bits * columns).div_ceil(8);
    if row_bytes == 0 {
        return Ok(data.to_vec());
    }
    let stride = row_bytes + 1;
    let mut output = Vec::new();
    let mut previous = vec![0u8; row_bytes];
    for row in data.chunks(stride) {
        if row.len() < stride {
            break;
        }
        let filter = row[0];
        let mut current = row[1..].to_vec();
        for index in 0..row_bytes {
            let left = if index >= bytes_per_pixel {
                current[index - bytes_per_pixel]
            } else {
                0
            };
            let up = previous[index];
            let up_left = if index >= bytes_per_pixel {
                previous[index - bytes_per_pixel]
            } else {
                0
            };
            current[index] = current[index].wrapping_add(match filter {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((left as u16 + up as u16) / 2) as u8,
                4 => paeth(left, up, up_left),
                other => return Err(err(format!("unsupported PNG predictor {other}"))),
            });
        }
        output.extend_from_slice(&current);
        previous = current;
    }
    Ok(output)
}

fn paeth(left: u8, up: u8, up_left: u8) -> u8 {
    let estimate = left as i16 + up as i16 - up_left as i16;
    let left_distance = (estimate - left as i16).abs();
    let up_distance = (estimate - up as i16).abs();
    let up_left_distance = (estimate - up_left as i16).abs();
    if left_distance <= up_distance && left_distance <= up_left_distance {
        left
    } else if up_distance <= up_left_distance {
        up
    } else {
        up_left
    }
}

fn ascii85(data: &[u8]) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    let mut group = Vec::new();
    let mut started = false;
    for byte in data {
        if !started {
            if byte.is_ascii_whitespace() {
                continue;
            }
            if *byte == b'<' && data.contains(&b'~') {
                started = true;
                continue;
            }
            started = true;
        }
        let byte = *byte;
        if byte.is_ascii_whitespace() {
            continue;
        }
        if byte == b'~' {
            break;
        }
        if byte == b'z' && group.is_empty() {
            output.extend_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        if !(b'!'..=b'u').contains(&byte) {
            return Err(err("invalid ASCII85 stream"));
        }
        group.push(byte - b'!');
        if group.len() == 5 {
            let mut value = 0u32;
            for digit in &group {
                value = value * 85 + u32::from(*digit);
            }
            output.extend_from_slice(&value.to_be_bytes());
            group.clear();
        }
    }
    if !group.is_empty() {
        let count = group.len();
        while group.len() < 5 {
            group.push(84);
        }
        let mut value = 0u32;
        for digit in &group {
            value = value * 85 + u32::from(*digit);
        }
        output.extend_from_slice(&value.to_be_bytes()[..count - 1]);
    }
    Ok(output)
}

fn ascii_hex(data: &[u8]) -> Result<Vec<u8>> {
    let mut digits = Vec::new();
    for byte in data {
        if *byte == b'>' {
            break;
        }
        if byte.is_ascii_hexdigit() {
            digits.push(*byte);
        } else if !byte.is_ascii_whitespace() {
            return Err(err("invalid ASCIIHex stream"));
        }
    }
    if digits.len() % 2 == 1 {
        digits.push(b'0');
    }
    let mut output = Vec::new();
    for pair in digits.chunks(2) {
        if pair.len() != 2 {
            continue;
        }
        let high = hex_value(pair[0]).ok_or_else(|| err("invalid ASCIIHex stream"))?;
        let low = hex_value(pair[1]).ok_or_else(|| err("invalid ASCIIHex stream"))?;
        output.push((high << 4) | low);
    }
    Ok(output)
}

fn run_length(data: &[u8]) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    let mut position = 0;
    while position < data.len() {
        let length = data[position];
        position += 1;
        if length == 128 {
            break;
        }
        if length < 128 {
            let count = usize::from(length) + 1;
            if position + count > data.len() {
                return Err(err("truncated RunLength stream"));
            }
            output.extend_from_slice(&data[position..position + count]);
            if output.len() > MAX_STREAM {
                return Err(err("RunLength stream expands beyond the limit"));
            }
            position += count;
        } else {
            let count = 257 - usize::from(length);
            let Some(byte) = data.get(position) else {
                return Err(err("truncated RunLength stream"));
            };
            output.extend(std::iter::repeat_n(*byte, count));
            if output.len() > MAX_STREAM {
                return Err(err("RunLength stream expands beyond the limit"));
            }
            position += 1;
        }
    }
    Ok(output)
}

fn parse_cmap(data: &[u8]) -> BTreeMap<Vec<u8>, String> {
    let mut mapping = BTreeMap::new();
    let mut lexer = Lexer::new(data);
    let mut tokens = Vec::new();
    while let Ok(Some(token)) = lexer.next() {
        tokens.push(token);
    }
    let mut index = 0;
    while index < tokens.len() {
        if let Token::Word(word) = &tokens[index] {
            if word == "beginbfchar" {
                index += 1;
                while index + 1 < tokens.len() {
                    if matches!(&tokens[index], Token::Word(value) if value == "endbfchar") {
                        break;
                    }
                    if let (Some(source), Some(destination)) =
                        (token_bytes(&tokens[index]), token_bytes(&tokens[index + 1]))
                    {
                        mapping.insert(source, utf16(&destination));
                    }
                    index += 2;
                }
            } else if word == "beginbfrange" {
                index += 1;
                while index + 2 < tokens.len() {
                    if matches!(&tokens[index], Token::Word(value) if value == "endbfrange") {
                        break;
                    }
                    let start = token_bytes(&tokens[index]);
                    let end = token_bytes(&tokens[index + 1]);
                    if let (Some(start), Some(end)) = (start, end) {
                        let start_number = bytes_number(&start);
                        let end_number = bytes_number(&end);
                        if let (Some(start_number), Some(end_number)) = (start_number, end_number)
                            && let Some(destination) = token_bytes(&tokens[index + 2])
                        {
                            for code in start_number..=end_number {
                                let key = number_bytes(code, start.len());
                                let value = increment_bytes(&destination, code - start_number);
                                mapping.insert(key, utf16(&value));
                            }
                        }
                    }
                    index += 3;
                }
            }
        }
        index += 1;
    }
    mapping
}

fn token_bytes(token: &Token) -> Option<Vec<u8>> {
    match token {
        Token::Str(bytes) => Some(bytes.clone()),
        Token::Name(name) => Some(name.as_bytes().to_vec()),
        _ => None,
    }
}

fn bytes_number(bytes: &[u8]) -> Option<u32> {
    let mut value = 0u32;
    for byte in bytes {
        value = value.checked_mul(256)?.checked_add(u32::from(*byte))?;
    }
    Some(value)
}

fn number_bytes(value: u32, width: usize) -> Vec<u8> {
    let full = value.to_be_bytes();
    full[4 - width.min(4)..].to_vec()
}

fn increment_bytes(bytes: &[u8], amount: u32) -> Vec<u8> {
    let value = bytes_number(bytes).unwrap_or(0).saturating_add(amount);
    number_bytes(value, bytes.len())
}

fn utf16(bytes: &[u8]) -> String {
    let mut units = Vec::new();
    for pair in bytes.chunks(2) {
        if pair.len() == 2 {
            units.push(u16::from_be_bytes([pair[0], pair[1]]));
        }
    }
    String::from_utf16_lossy(&units)
}

fn decode_text(value: &[u8], font: Option<&FontInfo>) -> String {
    if value.starts_with(&[0xfe, 0xff]) {
        return utf16(&value[2..]);
    }
    if let Some(font) = font
        && let Some(cmap) = &font.cmap
    {
        let width = if font.two_byte { 2 } else { 1 };
        let mut pieces = String::new();
        let mut mapped = false;
        for code in value.chunks(width) {
            if let Some(text) = cmap.get(code) {
                pieces.push_str(text);
                mapped = true;
            } else {
                pieces.push_str(&cp1252(code));
            }
        }
        if mapped {
            return pieces;
        }
    }
    cp1252(value)
}

fn cp1252(bytes: &[u8]) -> String {
    const EXTRA: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}',
        'ž', 'Ÿ',
    ];
    bytes
        .iter()
        .map(|byte| match byte {
            0x20..=0x7e | 0x0a | 0x0d | 0x09 => *byte as char,
            0x80..=0x9f => EXTRA[usize::from(*byte - 0x80)],
            0xa0..=0xff => char::from(*byte),
            _ => '\u{fffd}',
        })
        .collect()
}

fn extract_rules(content: &[u8]) -> Vec<Rule> {
    let mut rules = Vec::new();
    let mut operands: Vec<Value> = Vec::new();
    let mut parser = Parser::new(content);
    let mut path: Vec<(f64, f64)> = Vec::new();
    let mut start = None;
    let mut ctm = Matrix::IDENTITY;
    let mut saved: Vec<Matrix> = Vec::new();
    while let Ok(Some(token)) = parser.lexer.next() {
        match token {
            Token::ArrayStart => {
                let mut values = Vec::new();
                while let Ok(Some(inner)) = parser.lexer.next() {
                    if matches!(inner, Token::ArrayEnd) {
                        break;
                    }
                    if let Ok(value) = parser.value_from(inner) {
                        values.push(value);
                    }
                }
                operands.push(Value::Array(values));
            }
            Token::DictStart => {
                let _ = parser.value_from(Token::DictStart);
            }
            Token::Word(operator) => {
                let number = |index: usize| operands.get(index).and_then(Value::as_number);
                match operator.as_str() {
                    "q" => saved.push(ctm),
                    "Q" => {
                        if let Some(saved) = saved.pop() {
                            ctm = saved;
                        }
                    }
                    "cm" if operands.len() >= 6 => {
                        let matrix = Matrix {
                            a: number(0).unwrap_or(1.0),
                            b: number(1).unwrap_or(0.0),
                            c: number(2).unwrap_or(0.0),
                            d: number(3).unwrap_or(1.0),
                            e: number(4).unwrap_or(0.0),
                            f: number(5).unwrap_or(0.0),
                        };
                        ctm = ctm.multiply(matrix);
                    }
                    "m" if operands.len() >= 2 => {
                        let point = ctm.apply(number(0).unwrap_or(0.0), number(1).unwrap_or(0.0));
                        path.clear();
                        path.push(point);
                        start = Some(point);
                    }
                    "l" if operands.len() >= 2 => {
                        let point = ctm.apply(number(0).unwrap_or(0.0), number(1).unwrap_or(0.0));
                        path.push(point);
                    }
                    "re" if operands.len() >= 4 => {
                        let x = number(0).unwrap_or(0.0);
                        let y = number(1).unwrap_or(0.0);
                        let width = number(2).unwrap_or(0.0);
                        let height = number(3).unwrap_or(0.0);
                        path.clear();
                        path.extend([
                            ctm.apply(x, y),
                            ctm.apply(x + width, y),
                            ctm.apply(x + width, y + height),
                            ctm.apply(x, y + height),
                            ctm.apply(x, y),
                        ]);
                        start = Some(ctm.apply(x, y));
                    }
                    "h" => {
                        if let Some(first) = start {
                            path.push(first);
                        }
                    }
                    "S" | "s" | "B" | "b" | "B*" | "b*" | "f" | "F" | "f*" | "n" => {
                        for pair in path.windows(2) {
                            let (x1, y1) = pair[0];
                            let (x2, y2) = pair[1];
                            if (x1 - x2).abs() > 0.01 || (y1 - y2).abs() > 0.01 {
                                rules.push(Rule { x1, y1, x2, y2 });
                            }
                        }
                        path.clear();
                        start = None;
                    }
                    _ => {}
                }
                operands.clear();
            }
            other => {
                if let Ok(value) = parser.value_from(other) {
                    operands.push(value);
                }
            }
        }
    }
    rules
}

fn extract_fragments(content: &[u8], fonts: &BTreeMap<String, FontInfo>) -> Vec<Fragment> {
    let mut fragments = Vec::new();
    let mut operands: Vec<Value> = Vec::new();
    let mut parser = Parser::new(content);
    let mut x = 0.0;
    let mut y = 0.0;
    let mut line_x = 0.0;
    let mut line_y = 0.0;
    let mut leading = 14.4;
    let mut font_size = 0.0;
    let mut current_font: Option<FontInfo> = None;
    let mut ctm = Matrix::IDENTITY;
    let mut saved: Vec<Matrix> = Vec::new();
    while let Ok(Some(token)) = parser.lexer.next() {
        match token {
            Token::ArrayStart => {
                let mut values = Vec::new();
                while let Ok(Some(inner)) = parser.lexer.next() {
                    if matches!(inner, Token::ArrayEnd) {
                        break;
                    }
                    if let Ok(value) = parser.value_from(inner) {
                        values.push(value);
                    }
                }
                operands.push(Value::Array(values));
            }
            Token::DictStart => {
                let _ = parser.value_from(Token::DictStart);
            }
            Token::Word(operator) => {
                match operator.as_str() {
                    "q" => saved.push(ctm),
                    "Q" => {
                        if let Some(saved) = saved.pop() {
                            ctm = saved;
                        }
                    }
                    "cm" if operands.len() >= 6 => {
                        let matrix = Matrix {
                            a: operands[0].as_number().unwrap_or(1.0),
                            b: operands[1].as_number().unwrap_or(0.0),
                            c: operands[2].as_number().unwrap_or(0.0),
                            d: operands[3].as_number().unwrap_or(1.0),
                            e: operands[4].as_number().unwrap_or(0.0),
                            f: operands[5].as_number().unwrap_or(0.0),
                        };
                        ctm = ctm.multiply(matrix);
                    }
                    "BT" => {
                        x = 0.0;
                        y = 0.0;
                        line_x = 0.0;
                        line_y = 0.0;
                    }
                    "Tf" if operands.len() >= 2 => {
                        if let Value::Name(name) = &operands[operands.len() - 2] {
                            current_font = fonts.get(name).cloned();
                        }
                        font_size = operands.last().and_then(Value::as_number).unwrap_or(0.0);
                    }
                    "TL" if !operands.is_empty() => {
                        leading = operands
                            .last()
                            .and_then(Value::as_number)
                            .unwrap_or(leading);
                    }
                    "Tm" if operands.len() >= 6 => {
                        let text_x = operands[operands.len() - 2].as_number().unwrap_or(x);
                        let text_y = operands[operands.len() - 1].as_number().unwrap_or(y);
                        (x, y) = ctm.apply(text_x, text_y);
                        line_x = x;
                        line_y = y;
                    }
                    "Td" | "TD" if operands.len() >= 2 => {
                        line_x += operands[operands.len() - 2].as_number().unwrap_or(0.0);
                        line_y += operands[operands.len() - 1].as_number().unwrap_or(0.0);
                        (x, y) = ctm.apply(line_x, line_y);
                        if operator == "TD" {
                            leading = -operands[operands.len() - 1].as_number().unwrap_or(0.0);
                        }
                    }
                    "T*" => {
                        line_y -= leading;
                        (x, y) = ctm.apply(line_x, line_y);
                    }
                    "Tj" => {
                        if let Some(Value::Str(bytes)) = operands.last() {
                            fragments.push(Fragment {
                                x,
                                y,
                                text: decode_text(bytes, current_font.as_ref()),
                                size: font_size,
                            });
                        }
                    }
                    "TJ" => {
                        if let Some(Value::Array(items)) = operands.last() {
                            let mut text = String::new();
                            for item in items {
                                if let Value::Str(bytes) = item {
                                    text.push_str(&decode_text(bytes, current_font.as_ref()));
                                }
                            }
                            if !text.is_empty() {
                                fragments.push(Fragment {
                                    x,
                                    y,
                                    text,
                                    size: font_size,
                                });
                            }
                        }
                    }
                    "'" => {
                        line_y -= leading;
                        (x, y) = ctm.apply(line_x, line_y);
                        if let Some(Value::Str(bytes)) = operands.last() {
                            fragments.push(Fragment {
                                x,
                                y,
                                text: decode_text(bytes, current_font.as_ref()),
                                size: font_size,
                            });
                        }
                    }
                    "\"" => {
                        line_y -= leading;
                        (x, y) = ctm.apply(line_x, line_y);
                        if let Some(Value::Str(bytes)) = operands.last() {
                            fragments.push(Fragment {
                                x,
                                y,
                                text: decode_text(bytes, current_font.as_ref()),
                                size: font_size,
                            });
                        }
                    }
                    _ => {}
                }
                operands.clear();
            }
            other => {
                if let Ok(value) = parser.value_from(other) {
                    operands.push(value);
                }
            }
        }
    }
    fragments
}
