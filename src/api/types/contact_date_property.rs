pub use crate::prelude::*;

/// Built-in date property of a contact.
///
/// | Value | Meaning |
/// |---|---|
/// | `createdAt` | Contact creation date |
/// | `modifiedAt` | Last modification date |
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ContactDateProperty {
    CreatedAt,
    ModifiedAt,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ContactDateProperty {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CreatedAt => serializer.serialize_str("createdAt"),
            Self::ModifiedAt => serializer.serialize_str("modifiedAt"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ContactDateProperty {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "createdAt" => Ok(Self::CreatedAt),
            "modifiedAt" => Ok(Self::ModifiedAt),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ContactDateProperty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreatedAt => write!(f, "createdAt"),
            Self::ModifiedAt => write!(f, "modifiedAt"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
