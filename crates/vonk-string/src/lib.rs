#![doc = include_str!("../README.md")]
//!
//! [`slice_chars`] and [`truncate_chars`] borrow from the input. Reversing
//! text or formatting a label returns an owned string. Use
//! [`collapse_whitespace`] to keep punctuation and capitalization intact.

mod assets;
mod characters;
mod labels;
mod words;

pub use assets::{matches_wildcard, natural_cmp, split_numeric_suffix};
pub use characters::{reverse_chars, slice_chars, truncate_chars};
pub use labels::{ellipsize, format_named};
pub use words::{collapse_whitespace, to_kebab_case, to_snake_case};
