pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum ConsentGroupMembershipCondition {
    ConsentGroupMembershipAnyCondition(ConsentGroupMembershipAnyCondition),

    ConsentGroupMembershipNoneCondition(ConsentGroupMembershipNoneCondition),
}

impl ConsentGroupMembershipCondition {
    pub fn is_consent_group_membership_any_condition(&self) -> bool {
        matches!(self, Self::ConsentGroupMembershipAnyCondition(_))
    }

    pub fn is_consent_group_membership_none_condition(&self) -> bool {
        matches!(self, Self::ConsentGroupMembershipNoneCondition(_))
    }

    pub fn as_consent_group_membership_any_condition(
        &self,
    ) -> Option<&ConsentGroupMembershipAnyCondition> {
        match self {
            Self::ConsentGroupMembershipAnyCondition(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_consent_group_membership_any_condition(
        self,
    ) -> Option<ConsentGroupMembershipAnyCondition> {
        match self {
            Self::ConsentGroupMembershipAnyCondition(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_consent_group_membership_none_condition(
        &self,
    ) -> Option<&ConsentGroupMembershipNoneCondition> {
        match self {
            Self::ConsentGroupMembershipNoneCondition(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_consent_group_membership_none_condition(
        self,
    ) -> Option<ConsentGroupMembershipNoneCondition> {
        match self {
            Self::ConsentGroupMembershipNoneCondition(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for ConsentGroupMembershipCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConsentGroupMembershipAnyCondition(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ConsentGroupMembershipNoneCondition(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
