pub use crate::prelude::*;

/// Which email campaigns count.
///
/// | Value | Meaning |
/// |---|---|
/// | `any` | Marketing and transactional (default) |
/// | `marketing` | Marketing campaigns only |
/// | `transactional` | Transactional emails only |
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CampaignType {
    Any,
    Marketing,
    Transactional,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CampaignType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Any => serializer.serialize_str("any"),
            Self::Marketing => serializer.serialize_str("marketing"),
            Self::Transactional => serializer.serialize_str("transactional"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CampaignType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "any" => Ok(Self::Any),
            "marketing" => Ok(Self::Marketing),
            "transactional" => Ok(Self::Transactional),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CampaignType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Any => write!(f, "any"),
            Self::Marketing => write!(f, "marketing"),
            Self::Transactional => write!(f, "transactional"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
