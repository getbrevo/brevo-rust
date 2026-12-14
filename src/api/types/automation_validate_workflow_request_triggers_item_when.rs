pub use crate::prelude::*;

/// anniversary only. On the date, or before or after it by `offset`. Only the day and month are compared, so the trigger matches every year; a yearly send needs `reentry` allowed.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ValidateWorkflowRequestTriggersItemWhen {
    SameDay,
    BeforeTheDate,
    AfterTheDate,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ValidateWorkflowRequestTriggersItemWhen {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SameDay => serializer.serialize_str("same_day"),
            Self::BeforeTheDate => serializer.serialize_str("before_the_date"),
            Self::AfterTheDate => serializer.serialize_str("after_the_date"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ValidateWorkflowRequestTriggersItemWhen {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "same_day" => Ok(Self::SameDay),
            "before_the_date" => Ok(Self::BeforeTheDate),
            "after_the_date" => Ok(Self::AfterTheDate),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ValidateWorkflowRequestTriggersItemWhen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SameDay => write!(f, "same_day"),
            Self::BeforeTheDate => write!(f, "before_the_date"),
            Self::AfterTheDate => write!(f, "after_the_date"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
