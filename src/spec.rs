//! Parsing of the `--fields` specification.

use std::fmt;

/// One named slice of a packed integer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub width: u32,
}

/// Reasons a field specification is rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecError {
    Empty,
    EmptyName,
    BadWidth(String),
    DuplicateName(String),
}

impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpecError::Empty => write!(f, "field spec is empty"),
            SpecError::EmptyName => write!(f, "field name is empty"),
            SpecError::BadWidth(text) => write!(f, "invalid field width: {text}"),
            SpecError::DuplicateName(name) => write!(f, "duplicate field name: {name}"),
        }
    }
}

impl std::error::Error for SpecError {}

/// Split `qr:1,opcode:4,rcode:4` into ordered fields.
///
/// A missing width means one bit. Names keep their original case and must be
/// unique, because the printed table uses them as row labels.
pub fn parse_fields(spec: &str) -> Result<Vec<Field>, SpecError> {
    let mut fields: Vec<Field> = Vec::new();
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return Err(SpecError::Empty);
        }
        let (name, width) = match part.split_once(':') {
            Some((raw_name, raw_width)) => {
                let width = raw_width
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| SpecError::BadWidth(raw_width.trim().to_string()))?;
                (raw_name.trim(), width)
            }
            None => (part, 1),
        };
        if name.is_empty() {
            return Err(SpecError::EmptyName);
        }
        if width == 0 || width > 64 {
            return Err(SpecError::BadWidth(width.to_string()));
        }
        if fields.iter().any(|existing| existing.name == name) {
            return Err(SpecError::DuplicateName(name.to_string()));
        }
        fields.push(Field {
            name: name.to_string(),
            width,
        });
    }
    if fields.is_empty() {
        return Err(SpecError::Empty);
    }
    Ok(fields)
}

/// Sum of every declared width, used to bound the accepted value.
pub fn total_width(fields: &[Field]) -> u32 {
    fields.iter().map(|field| field.width).sum()
}
