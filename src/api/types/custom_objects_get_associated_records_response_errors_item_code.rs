pub use crate::prelude::*;

/// `not_found`: no record of `object_type` matches the identifier. `invalid_identifier`: the value is not valid for `identifier_type`, for example empty, or not a positive integer for `object_id` or `contact_id`. `duplicate_identifier`: the identifier names the same source record as an earlier identifier, so its associated records are returned only once, under the earlier identifier.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetAssociatedRecordsResponseErrorsItemCode {
    NotFound,
    InvalidIdentifier,
    DuplicateIdentifier,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetAssociatedRecordsResponseErrorsItemCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::NotFound => serializer.serialize_str("not_found"),
            Self::InvalidIdentifier => serializer.serialize_str("invalid_identifier"),
            Self::DuplicateIdentifier => serializer.serialize_str("duplicate_identifier"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetAssociatedRecordsResponseErrorsItemCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "not_found" => Ok(Self::NotFound),
            "invalid_identifier" => Ok(Self::InvalidIdentifier),
            "duplicate_identifier" => Ok(Self::DuplicateIdentifier),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetAssociatedRecordsResponseErrorsItemCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "not_found"),
            Self::InvalidIdentifier => write!(f, "invalid_identifier"),
            Self::DuplicateIdentifier => write!(f, "duplicate_identifier"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
