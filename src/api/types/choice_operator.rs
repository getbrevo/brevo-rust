pub use crate::prelude::*;

/// Option-id test for category and multiple-choice attributes.
///
/// | Value | Meaning |
/// |---|---|
/// | `in` | Has any of the option ids |
/// | `notIn` | Has none of the option ids |
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ChoiceOperator {
    In,
    NotIn,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ChoiceOperator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::In => serializer.serialize_str("in"),
            Self::NotIn => serializer.serialize_str("notIn"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ChoiceOperator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "in" => Ok(Self::In),
            "notIn" => Ok(Self::NotIn),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ChoiceOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::In => write!(f, "in"),
            Self::NotIn => write!(f, "notIn"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
