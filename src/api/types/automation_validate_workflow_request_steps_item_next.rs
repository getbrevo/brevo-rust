pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum ValidateWorkflowRequestStepsItemNext {
    OptionalInteger(Option<i64>),

    OptionalString(Option<String>),
}

impl ValidateWorkflowRequestStepsItemNext {
    pub fn is_optional_integer(&self) -> bool {
        matches!(self, Self::OptionalInteger(_))
    }

    pub fn is_optional_string(&self) -> bool {
        matches!(self, Self::OptionalString(_))
    }

    pub fn as_optional_integer(&self) -> Option<&i64> {
        match self {
            Self::OptionalInteger(value) => value.as_ref(),
            _ => None,
        }
    }

    pub fn into_optional_integer(self) -> Option<i64> {
        match self {
            Self::OptionalInteger(value) => value,
            _ => None,
        }
    }

    pub fn as_optional_string(&self) -> Option<&str> {
        match self {
            Self::OptionalString(value) => value.as_deref(),
            _ => None,
        }
    }

    pub fn into_optional_string(self) -> Option<String> {
        match self {
            Self::OptionalString(value) => value,
            _ => None,
        }
    }
}
