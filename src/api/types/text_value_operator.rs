pub use crate::prelude::*;

/// Text comparison. Case-insensitive.
///
/// | Value | Meaning |
/// |---|---|
/// | `equals` | Equals any of the values |
/// | `notEquals` | Equals none of the values |
/// | `contains` | Contains any of the values |
/// | `notContains` | Contains none of the values |
/// | `startsWith` | Starts with any of the values |
/// | `notStartsWith` | Starts with none of the values |
/// | `endsWith` | Ends with any of the values |
/// | `notEndsWith` | Ends with none of the values |
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TextValueOperator {
    Equals,
    NotEquals,
    Contains,
    NotContains,
    StartsWith,
    NotStartsWith,
    EndsWith,
    NotEndsWith,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TextValueOperator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Equals => serializer.serialize_str("equals"),
            Self::NotEquals => serializer.serialize_str("notEquals"),
            Self::Contains => serializer.serialize_str("contains"),
            Self::NotContains => serializer.serialize_str("notContains"),
            Self::StartsWith => serializer.serialize_str("startsWith"),
            Self::NotStartsWith => serializer.serialize_str("notStartsWith"),
            Self::EndsWith => serializer.serialize_str("endsWith"),
            Self::NotEndsWith => serializer.serialize_str("notEndsWith"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TextValueOperator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "equals" => Ok(Self::Equals),
            "notEquals" => Ok(Self::NotEquals),
            "contains" => Ok(Self::Contains),
            "notContains" => Ok(Self::NotContains),
            "startsWith" => Ok(Self::StartsWith),
            "notStartsWith" => Ok(Self::NotStartsWith),
            "endsWith" => Ok(Self::EndsWith),
            "notEndsWith" => Ok(Self::NotEndsWith),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TextValueOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Equals => write!(f, "equals"),
            Self::NotEquals => write!(f, "notEquals"),
            Self::Contains => write!(f, "contains"),
            Self::NotContains => write!(f, "notContains"),
            Self::StartsWith => write!(f, "startsWith"),
            Self::NotStartsWith => write!(f, "notStartsWith"),
            Self::EndsWith => write!(f, "endsWith"),
            Self::NotEndsWith => write!(f, "notEndsWith"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
