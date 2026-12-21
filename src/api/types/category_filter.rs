pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum CategoryFilter {
    CategoryChoiceFilter(CategoryChoiceFilter),

    CategoryPresenceFilter(CategoryPresenceFilter),
}

impl CategoryFilter {
    pub fn is_category_choice_filter(&self) -> bool {
        matches!(self, Self::CategoryChoiceFilter(_))
    }

    pub fn is_category_presence_filter(&self) -> bool {
        matches!(self, Self::CategoryPresenceFilter(_))
    }

    pub fn as_category_choice_filter(&self) -> Option<&CategoryChoiceFilter> {
        match self {
            Self::CategoryChoiceFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_category_choice_filter(self) -> Option<CategoryChoiceFilter> {
        match self {
            Self::CategoryChoiceFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_category_presence_filter(&self) -> Option<&CategoryPresenceFilter> {
        match self {
            Self::CategoryPresenceFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_category_presence_filter(self) -> Option<CategoryPresenceFilter> {
        match self {
            Self::CategoryPresenceFilter(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CategoryFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CategoryChoiceFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CategoryPresenceFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
