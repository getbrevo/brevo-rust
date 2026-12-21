pub use crate::prelude::*;

/// Numeric comparison against one value.
///
/// | Value | Meaning |
/// |---|---|
/// | `equals` | = value |
/// | `notEquals` | ≠ value |
/// | `greaterThan` | > value |
/// | `greaterThanOrEqual` | ≥ value |
/// | `lessThan` | < value |
/// | `lessThanOrEqual` | ≤ value |
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NumberCompareOperator {
    Equals,
    NotEquals,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for NumberCompareOperator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Equals => serializer.serialize_str("equals"),
            Self::NotEquals => serializer.serialize_str("notEquals"),
            Self::GreaterThan => serializer.serialize_str("greaterThan"),
            Self::GreaterThanOrEqual => serializer.serialize_str("greaterThanOrEqual"),
            Self::LessThan => serializer.serialize_str("lessThan"),
            Self::LessThanOrEqual => serializer.serialize_str("lessThanOrEqual"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for NumberCompareOperator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "equals" => Ok(Self::Equals),
            "notEquals" => Ok(Self::NotEquals),
            "greaterThan" => Ok(Self::GreaterThan),
            "greaterThanOrEqual" => Ok(Self::GreaterThanOrEqual),
            "lessThan" => Ok(Self::LessThan),
            "lessThanOrEqual" => Ok(Self::LessThanOrEqual),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for NumberCompareOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Equals => write!(f, "equals"),
            Self::NotEquals => write!(f, "notEquals"),
            Self::GreaterThan => write!(f, "greaterThan"),
            Self::GreaterThanOrEqual => write!(f, "greaterThanOrEqual"),
            Self::LessThan => write!(f, "lessThan"),
            Self::LessThanOrEqual => write!(f, "lessThanOrEqual"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
