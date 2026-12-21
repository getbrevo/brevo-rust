pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum ListMembershipCondition {
    ListMembershipAnyCondition(ListMembershipAnyCondition),

    ListMembershipNoneCondition(ListMembershipNoneCondition),
}

impl ListMembershipCondition {
    pub fn is_list_membership_any_condition(&self) -> bool {
        matches!(self, Self::ListMembershipAnyCondition(_))
    }

    pub fn is_list_membership_none_condition(&self) -> bool {
        matches!(self, Self::ListMembershipNoneCondition(_))
    }

    pub fn as_list_membership_any_condition(&self) -> Option<&ListMembershipAnyCondition> {
        match self {
            Self::ListMembershipAnyCondition(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_list_membership_any_condition(self) -> Option<ListMembershipAnyCondition> {
        match self {
            Self::ListMembershipAnyCondition(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_list_membership_none_condition(&self) -> Option<&ListMembershipNoneCondition> {
        match self {
            Self::ListMembershipNoneCondition(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_list_membership_none_condition(self) -> Option<ListMembershipNoneCondition> {
        match self {
            Self::ListMembershipNoneCondition(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for ListMembershipCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ListMembershipAnyCondition(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ListMembershipNoneCondition(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
