pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum BooleanFilter {
    BooleanEqualsFilter(BooleanEqualsFilter),

    BooleanPresenceFilter(BooleanPresenceFilter),
}

impl BooleanFilter {
    pub fn is_boolean_equals_filter(&self) -> bool {
        matches!(self, Self::BooleanEqualsFilter(_))
    }

    pub fn is_boolean_presence_filter(&self) -> bool {
        matches!(self, Self::BooleanPresenceFilter(_))
    }

    pub fn as_boolean_equals_filter(&self) -> Option<&BooleanEqualsFilter> {
        match self {
            Self::BooleanEqualsFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_boolean_equals_filter(self) -> Option<BooleanEqualsFilter> {
        match self {
            Self::BooleanEqualsFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_boolean_presence_filter(&self) -> Option<&BooleanPresenceFilter> {
        match self {
            Self::BooleanPresenceFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_boolean_presence_filter(self) -> Option<BooleanPresenceFilter> {
        match self {
            Self::BooleanPresenceFilter(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for BooleanFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BooleanEqualsFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::BooleanPresenceFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
