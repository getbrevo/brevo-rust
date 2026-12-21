pub use crate::prelude::*;

/// Presence test.
///
/// | Value | Meaning |
/// |---|---|
/// | `isSet` | The field has a value |
/// | `isNotSet` | The field is empty |
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PresenceOperator {
    IsSet,
    IsNotSet,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PresenceOperator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::IsSet => serializer.serialize_str("isSet"),
            Self::IsNotSet => serializer.serialize_str("isNotSet"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PresenceOperator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "isSet" => Ok(Self::IsSet),
            "isNotSet" => Ok(Self::IsNotSet),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PresenceOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IsSet => write!(f, "isSet"),
            Self::IsNotSet => write!(f, "isNotSet"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
