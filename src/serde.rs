use core::fmt;

use serde::de::{Deserialize, Deserializer, Error, Visitor};
use serde::ser::{Serialize, Serializer};

use crate::AvsNumber;

/// Serializes as a dotted string, such as `"756.9217.0769.85"`.
impl Serialize for AvsNumber {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// Deserializes from a dotted or compact string, and validates it.
///
/// Integers are rejected, and the format's own type error may quote the integer.
impl<'de> Deserialize<'de> for AvsNumber {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(AvsNumberVisitor)
    }
}

struct AvsNumberVisitor;

impl Visitor<'_> for AvsNumberVisitor {
    type Value = AvsNumber;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an AVS number as a string")
    }

    fn visit_str<E: Error>(self, s: &str) -> Result<Self::Value, E> {
        s.parse().map_err(E::custom)
    }
}
