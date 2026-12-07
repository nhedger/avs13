use core::error::Error;
use core::fmt;

/// The reason a value is not a well-formed AVS number.
///
/// Errors never contain the rejected input, so they are safe to log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParseAvsError {
    /// The input contains something other than ASCII digits and dots.
    InvalidCharacter,
    /// The input does not have exactly 13 digits.
    InvalidLength,
    /// The dots are not placed as in `756.9217.0769.85`.
    InvalidGrouping,
    /// The number does not start with `756`.
    InvalidPrefix,
    /// The check digit does not match the other digits, which usually means a typo.
    InvalidChecksum,
    /// The input is laid out like the 11-digit format replaced in 2008 (`123.45.678.901`).
    LegacyFormat,
}

impl fmt::Display for ParseAvsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidCharacter => "AVS number may only contain digits and dots",
            Self::InvalidLength => "AVS number must have 13 digits",
            Self::InvalidGrouping => "AVS number must be grouped as 756.XXXX.XXXX.XX",
            Self::InvalidPrefix => "AVS number must start with 756",
            Self::InvalidChecksum => "AVS number has an invalid check digit",
            Self::LegacyFormat => "11-digit AVS numbers are no longer valid",
        })
    }
}

impl Error for ParseAvsError {}
