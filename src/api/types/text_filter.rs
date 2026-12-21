pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum TextFilter {
    TextValueFilter(TextValueFilter),

    TextPresenceFilter(TextPresenceFilter),
}

impl TextFilter {
    pub fn is_text_value_filter(&self) -> bool {
        matches!(self, Self::TextValueFilter(_))
    }

    pub fn is_text_presence_filter(&self) -> bool {
        matches!(self, Self::TextPresenceFilter(_))
    }

    pub fn as_text_value_filter(&self) -> Option<&TextValueFilter> {
        match self {
            Self::TextValueFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_text_value_filter(self) -> Option<TextValueFilter> {
        match self {
            Self::TextValueFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_text_presence_filter(&self) -> Option<&TextPresenceFilter> {
        match self {
            Self::TextPresenceFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_text_presence_filter(self) -> Option<TextPresenceFilter> {
        match self {
            Self::TextPresenceFilter(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for TextFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TextValueFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::TextPresenceFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
