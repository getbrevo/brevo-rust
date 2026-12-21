pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum NumberFilter {
    NumberCompareFilter(NumberCompareFilter),

    NumberBetweenFilter(NumberBetweenFilter),

    NumberPresenceFilter(NumberPresenceFilter),
}

impl NumberFilter {
    pub fn is_number_compare_filter(&self) -> bool {
        matches!(self, Self::NumberCompareFilter(_))
    }

    pub fn is_number_between_filter(&self) -> bool {
        matches!(self, Self::NumberBetweenFilter(_))
    }

    pub fn is_number_presence_filter(&self) -> bool {
        matches!(self, Self::NumberPresenceFilter(_))
    }

    pub fn as_number_compare_filter(&self) -> Option<&NumberCompareFilter> {
        match self {
            Self::NumberCompareFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_number_compare_filter(self) -> Option<NumberCompareFilter> {
        match self {
            Self::NumberCompareFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_number_between_filter(&self) -> Option<&NumberBetweenFilter> {
        match self {
            Self::NumberBetweenFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_number_between_filter(self) -> Option<NumberBetweenFilter> {
        match self {
            Self::NumberBetweenFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_number_presence_filter(&self) -> Option<&NumberPresenceFilter> {
        match self {
            Self::NumberPresenceFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_number_presence_filter(self) -> Option<NumberPresenceFilter> {
        match self {
            Self::NumberPresenceFilter(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for NumberFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NumberCompareFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::NumberBetweenFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::NumberPresenceFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
