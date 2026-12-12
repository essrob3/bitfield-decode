//! Decode packed integers into named bitfield slices.

pub mod decode;
pub mod spec;

pub use decode::{decode, format_rows, DecodeError, Decoded};
pub use spec::{parse_fields, total_width, Field, SpecError};
