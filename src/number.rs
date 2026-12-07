use core::fmt;
use core::str::FromStr;

use crate::ParseAvsError;

/// ISO 3166-1 numeric code of Switzerland, which starts every AVS number.
const PREFIX: u64 = 756;

const DIGITS: usize = 13;

/// Digits per dot-separated group: `756.9217.0769.85`.
const GROUPS: [usize; 4] = [3, 4, 4, 2];

/// Digits per group in the format replaced in 2008: `123.45.678.901`.
const LEGACY_GROUPS: [usize; 4] = [3, 2, 3, 3];

/// A well-formed Swiss AVS (AHV) number.
///
/// Parse one from its dotted or compact form, or convert it from a `u64`. Parsing is
/// strict: trim surrounding whitespace first if the input comes from a person.
///
/// [`Display`](fmt::Display) writes the full dotted number, while [`Debug`](fmt::Debug)
/// masks all but the last two digits.
///
/// # Examples
///
/// ```
/// use avs13::{AvsNumber, ParseAvsError};
///
/// # fn main() -> Result<(), ParseAvsError> {
/// let avs: AvsNumber = "756.9217.0769.85".parse()?;
/// assert_eq!(avs, AvsNumber::try_from(7569217076985)?);
///
/// let typo = "756.9217.0769.84".parse::<AvsNumber>();
/// assert_eq!(typo, Err(ParseAvsError::InvalidChecksum));
/// # Ok(())
/// # }
/// ```
// Holds only the nine random digits: the prefix is fixed and the check digit is derived.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AvsNumber(u32);

impl AvsNumber {
    /// Returns a value that displays the number without dots.
    ///
    /// # Examples
    ///
    /// ```
    /// # fn main() -> Result<(), avs13::ParseAvsError> {
    /// let avs: avs13::AvsNumber = "756.9217.0769.85".parse()?;
    /// assert_eq!(avs.compact().to_string(), "7569217076985");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn compact(self) -> Compact {
        Compact(self)
    }

    /// Checks the prefix and check digit of a value already known to have 13 digits.
    fn from_13_digits(value: u64) -> Result<Self, ParseAvsError> {
        if value / 10_000_000_000 != PREFIX {
            return Err(ParseAvsError::InvalidPrefix);
        }
        // Nine digits always fit in a `u32`.
        let number = Self((value / 10 % 1_000_000_000) as u32);
        if u64::from(number) != value {
            return Err(ParseAvsError::InvalidChecksum);
        }
        Ok(number)
    }
}

impl FromStr for AvsNumber {
    type Err = ParseAvsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if !s.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
            return Err(ParseAvsError::InvalidCharacter);
        }
        if is_grouped(s, LEGACY_GROUPS) {
            return Err(ParseAvsError::LegacyFormat);
        }

        let digits = s.bytes().filter(u8::is_ascii_digit);
        if digits.clone().count() != DIGITS {
            return Err(ParseAvsError::InvalidLength);
        }
        if s.contains('.') && !is_grouped(s, GROUPS) {
            return Err(ParseAvsError::InvalidGrouping);
        }

        Self::from_13_digits(digits.fold(0, |value, b| value * 10 + u64::from(b - b'0')))
    }
}

impl TryFrom<&str> for AvsNumber {
    type Error = ParseAvsError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl TryFrom<u64> for AvsNumber {
    type Error = ParseAvsError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        if !(1_000_000_000_000..10_000_000_000_000).contains(&value) {
            return Err(ParseAvsError::InvalidLength);
        }
        Self::from_13_digits(value)
    }
}

impl From<AvsNumber> for u64 {
    /// Returns all 13 digits as an integer.
    fn from(number: AvsNumber) -> Self {
        let body = PREFIX * 1_000_000_000 + u64::from(number.0);
        body * 10 + check_digit(body)
    }
}

impl fmt::Display for AvsNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = u64::from(*self);
        write!(
            f,
            "{PREFIX}.{:04}.{:04}.{:02}",
            value / 1_000_000 % 10_000,
            value / 100 % 10_000,
            value % 100,
        )
    }
}

impl fmt::Debug for AvsNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "AvsNumber({PREFIX}.****.****.{:02})",
            u64::from(*self) % 100
        )
    }
}

/// Displays an [`AvsNumber`] without dots; created by [`AvsNumber::compact`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Compact(AvsNumber);

impl fmt::Display for Compact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&u64::from(self.0), f)
    }
}

/// Returns whether `s` consists of dot-separated groups of the given lengths.
fn is_grouped(s: &str, groups: [usize; 4]) -> bool {
    s.split('.').map(str::len).eq(groups)
}

/// Computes the EAN-13 check digit, weighting digits 3, 1, 3, 1... from the right.
fn check_digit(mut body: u64) -> u64 {
    let mut sum = 0;
    let mut weight = 3;
    while body > 0 {
        sum += body % 10 * weight;
        weight = 4 - weight;
        body /= 10;
    }
    (10 - sum % 10) % 10
}
