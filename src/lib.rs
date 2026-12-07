//! Parse, validate and format Swiss AVS (AHV) social security numbers.
//!
//! An AVS number, also called NAVS13 or AHVN13, has 13 digits: the country code `756`,
//! nine random digits, and an EAN-13 check digit. [`AvsNumber`] can only hold a
//! well-formed one.
//!
//! Well-formed does not mean issued: only an official register can tell whether a
//! number was assigned, and to whom.
//!
//! # Examples
//!
//! ```
//! use avs13::AvsNumber;
//!
//! # fn main() -> Result<(), avs13::ParseAvsError> {
//! let avs: AvsNumber = "7569217076985".parse()?;
//!
//! assert_eq!(avs.to_string(), "756.9217.0769.85");
//! assert_eq!(avs.compact().to_string(), "7569217076985");
//!
//! // `Debug` is masked, to keep numbers out of logs.
//! assert_eq!(format!("{avs:?}"), "AvsNumber(756.****.****.85)");
//! # Ok(())
//! # }
//! ```
//!
//! # Features
//!
//! - `serde`: implements `Serialize` and `Deserialize` for [`AvsNumber`].
//!
//! The crate is `no_std` and never allocates.

#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod error;
mod number;
#[cfg(feature = "serde")]
mod serde;

pub use error::ParseAvsError;
pub use number::{AvsNumber, Compact};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
