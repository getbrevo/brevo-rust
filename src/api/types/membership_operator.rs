pub use crate::prelude::*;

/// Membership test against a list of ids.
///
/// | Value | Meaning |
/// |---|---|
/// | `inAny` | Member of at least one of the given ids |
/// | `notInAny` | Member of none of the given ids |
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MembershipOperator {
    InAny,
    NotInAny,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for MembershipOperator {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::InAny => serializer.serialize_str("inAny"),
            Self::NotInAny => serializer.serialize_str("notInAny"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for MembershipOperator {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "inAny" => Ok(Self::InAny),
            "notInAny" => Ok(Self::NotInAny),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for MembershipOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InAny => write!(f, "inAny"),
            Self::NotInAny => write!(f, "notInAny"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
