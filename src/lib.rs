//! Decode packed integers into named bitfield slices.

pub mod spec;

pub use spec::{parse_fields, total_width, Field, SpecError};
