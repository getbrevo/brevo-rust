pub use crate::prelude::*;

/// trigger or step
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetAutomationStepSchemaResponseXKind {
    Trigger,
    Step,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetAutomationStepSchemaResponseXKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Trigger => serializer.serialize_str("trigger"),
            Self::Step => serializer.serialize_str("step"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetAutomationStepSchemaResponseXKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "trigger" => Ok(Self::Trigger),
            "step" => Ok(Self::Step),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetAutomationStepSchemaResponseXKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Trigger => write!(f, "trigger"),
            Self::Step => write!(f, "step"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
