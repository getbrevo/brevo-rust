pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum DateFilter {
    DateInTimeframeFilter(DateInTimeframeFilter),

    DatePresenceFilter(DatePresenceFilter),
}

impl DateFilter {
    pub fn is_date_in_timeframe_filter(&self) -> bool {
        matches!(self, Self::DateInTimeframeFilter(_))
    }

    pub fn is_date_presence_filter(&self) -> bool {
        matches!(self, Self::DatePresenceFilter(_))
    }

    pub fn as_date_in_timeframe_filter(&self) -> Option<&DateInTimeframeFilter> {
        match self {
            Self::DateInTimeframeFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_date_in_timeframe_filter(self) -> Option<DateInTimeframeFilter> {
        match self {
            Self::DateInTimeframeFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_date_presence_filter(&self) -> Option<&DatePresenceFilter> {
        match self {
            Self::DatePresenceFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_date_presence_filter(self) -> Option<DatePresenceFilter> {
        match self {
            Self::DatePresenceFilter(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for DateFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DateInTimeframeFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::DatePresenceFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
