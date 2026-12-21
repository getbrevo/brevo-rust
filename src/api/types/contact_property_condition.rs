pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ContactPropertyCondition {
    ContactEmailCondition(ContactEmailCondition),

    ContactDateCondition(ContactDateCondition),
}

impl ContactPropertyCondition {
    pub fn is_contact_email_condition(&self) -> bool {
        matches!(self, Self::ContactEmailCondition(_))
    }

    pub fn is_contact_date_condition(&self) -> bool {
        matches!(self, Self::ContactDateCondition(_))
    }

    pub fn as_contact_email_condition(&self) -> Option<&ContactEmailCondition> {
        match self {
            Self::ContactEmailCondition(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_contact_email_condition(self) -> Option<ContactEmailCondition> {
        match self {
            Self::ContactEmailCondition(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_contact_date_condition(&self) -> Option<&ContactDateCondition> {
        match self {
            Self::ContactDateCondition(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_contact_date_condition(self) -> Option<ContactDateCondition> {
        match self {
            Self::ContactDateCondition(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for ContactPropertyCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContactEmailCondition(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ContactDateCondition(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
