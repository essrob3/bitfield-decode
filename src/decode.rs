//! Splitting a packed integer into named fields.

use std::fmt;

use crate::spec::{total_width, Field};

/// A single field recovered from a packed integer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    pub name: String,
    pub width: u32,
    pub value: u64,
}

/// Reasons a packed value cannot be split.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    TooWide(u32),
    OutOfRange { value: u64, width: u32 },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::TooWide(width) => {
                write!(f, "field widths total {width} bits, at most 64 fit")
            }
            DecodeError::OutOfRange { value, width } => {
                write!(f, "value {value} does not fit in the {width} declared bits")
            }
        }
    }
}

impl std::error::Error for DecodeError {}

/// Slice `value` from the most significant bit downwards.
pub fn decode(value: u64, fields: &[Field]) -> Result<Vec<Decoded>, DecodeError> {
    let total = total_width(fields);
    if total > 64 {
        return Err(DecodeError::TooWide(total));
    }
    if total < 64 && value >> total != 0 {
        return Err(DecodeError::OutOfRange { value, width: total });
    }
    let mut shift = total;
    let mut rows = Vec::with_capacity(fields.len());
    for field in fields {
        shift -= field.width;
        let mask = if field.width == 64 {
            u64::MAX
        } else {
            (1u64 << field.width) - 1
        };
        rows.push(Decoded {
            name: field.name.clone(),
            width: field.width,
            value: (value >> shift) & mask,
        });
    }
    Ok(rows)
}

/// Render decoded rows as a small aligned table.
pub fn format_rows(rows: &[Decoded]) -> String {
    let label_width = rows
        .iter()
        .map(|row| row.name.len())
        .max()
        .unwrap_or(0)
        .max("field".len());
    let mut out = String::new();
    out.push_str(&format!(
        "{:<w$}  {:>4}  {:>20}  {:>6}\n",
        "field",
        "bits",
        "value",
        "hex",
        w = label_width
    ));
    for row in rows {
        out.push_str(&format!(
            "{:<w$}  {:>4}  {:>20}  {:#6x}\n",
            row.name,
            row.width,
            row.value,
            row.value,
            w = label_width
        ));
    }
    out
}
