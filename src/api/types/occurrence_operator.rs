pub use crate::prelude::*;

/// How many times the activity happened in the timeframe.
///
/// | Value | Meaning |
/// |---|---|
/// | `atLeast` | count ≥ N (default, N = 1) |
/// | `moreThan` | count > N |
/// | `equals` | count = N |
/// | `atMost` | count ≤ N, also matches contacts who never did it |
/// | `lessThan` | count < N, also matches contacts who never did it |
/// | `notEquals` | count ≠ N, also matches contacts who never did it |
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OccurrenceOperator {
    AtLeast,
    MoreThan,
    Equals,
    AtMost,
    LessThan,
    NotEquals,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for OccurrenceOperator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AtLeast => serializer.serialize_str("atLeast"),
            Self::MoreThan => serializer.serialize_str("moreThan"),
            Self::Equals => serializer.serialize_str("equals"),
            Self::AtMost => serializer.serialize_str("atMost"),
            Self::LessThan => serializer.serialize_str("lessThan"),
            Self::NotEquals => serializer.serialize_str("notEquals"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for OccurrenceOperator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "atLeast" => Ok(Self::AtLeast),
            "moreThan" => Ok(Self::MoreThan),
            "equals" => Ok(Self::Equals),
            "atMost" => Ok(Self::AtMost),
            "lessThan" => Ok(Self::LessThan),
            "notEquals" => Ok(Self::NotEquals),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for OccurrenceOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AtLeast => write!(f, "atLeast"),
            Self::MoreThan => write!(f, "moreThan"),
            Self::Equals => write!(f, "equals"),
            Self::AtMost => write!(f, "atMost"),
            Self::LessThan => write!(f, "lessThan"),
            Self::NotEquals => write!(f, "notEquals"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
