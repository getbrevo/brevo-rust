pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum MultipleCategoryFilter {
    MultipleCategoryChoiceFilter(MultipleCategoryChoiceFilter),

    MultipleCategoryPresenceFilter(MultipleCategoryPresenceFilter),
}

impl MultipleCategoryFilter {
    pub fn is_multiple_category_choice_filter(&self) -> bool {
        matches!(self, Self::MultipleCategoryChoiceFilter(_))
    }

    pub fn is_multiple_category_presence_filter(&self) -> bool {
        matches!(self, Self::MultipleCategoryPresenceFilter(_))
    }

    pub fn as_multiple_category_choice_filter(&self) -> Option<&MultipleCategoryChoiceFilter> {
        match self {
            Self::MultipleCategoryChoiceFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_multiple_category_choice_filter(self) -> Option<MultipleCategoryChoiceFilter> {
        match self {
            Self::MultipleCategoryChoiceFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_multiple_category_presence_filter(&self) -> Option<&MultipleCategoryPresenceFilter> {
        match self {
            Self::MultipleCategoryPresenceFilter(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_multiple_category_presence_filter(self) -> Option<MultipleCategoryPresenceFilter> {
        match self {
            Self::MultipleCategoryPresenceFilter(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for MultipleCategoryFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MultipleCategoryChoiceFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::MultipleCategoryPresenceFilter(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
