pub use crate::prelude::*;

/// Step type, as listed by `GET /automation/catalog`
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ValidateWorkflowRequestStepsItemType {
    SendEmail,
    TimeDelay,
    AddToList,
    RemoveFromList,
    UpdateContactAttribute,
    CallWebhook,
    SendSms,
    DeleteContact,
    BlocklistContact,
    StartAnotherWorkflow,
    GoToStep,
    PercentageSplit,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ValidateWorkflowRequestStepsItemType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SendEmail => serializer.serialize_str("send_email"),
            Self::TimeDelay => serializer.serialize_str("time_delay"),
            Self::AddToList => serializer.serialize_str("add_to_list"),
            Self::RemoveFromList => serializer.serialize_str("remove_from_list"),
            Self::UpdateContactAttribute => serializer.serialize_str("update_contact_attribute"),
            Self::CallWebhook => serializer.serialize_str("call_webhook"),
            Self::SendSms => serializer.serialize_str("send_sms"),
            Self::DeleteContact => serializer.serialize_str("delete_contact"),
            Self::BlocklistContact => serializer.serialize_str("blocklist_contact"),
            Self::StartAnotherWorkflow => serializer.serialize_str("start_another_workflow"),
            Self::GoToStep => serializer.serialize_str("go_to_step"),
            Self::PercentageSplit => serializer.serialize_str("percentage_split"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ValidateWorkflowRequestStepsItemType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "send_email" => Ok(Self::SendEmail),
            "time_delay" => Ok(Self::TimeDelay),
            "add_to_list" => Ok(Self::AddToList),
            "remove_from_list" => Ok(Self::RemoveFromList),
            "update_contact_attribute" => Ok(Self::UpdateContactAttribute),
            "call_webhook" => Ok(Self::CallWebhook),
            "send_sms" => Ok(Self::SendSms),
            "delete_contact" => Ok(Self::DeleteContact),
            "blocklist_contact" => Ok(Self::BlocklistContact),
            "start_another_workflow" => Ok(Self::StartAnotherWorkflow),
            "go_to_step" => Ok(Self::GoToStep),
            "percentage_split" => Ok(Self::PercentageSplit),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ValidateWorkflowRequestStepsItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SendEmail => write!(f, "send_email"),
            Self::TimeDelay => write!(f, "time_delay"),
            Self::AddToList => write!(f, "add_to_list"),
            Self::RemoveFromList => write!(f, "remove_from_list"),
            Self::UpdateContactAttribute => write!(f, "update_contact_attribute"),
            Self::CallWebhook => write!(f, "call_webhook"),
            Self::SendSms => write!(f, "send_sms"),
            Self::DeleteContact => write!(f, "delete_contact"),
            Self::BlocklistContact => write!(f, "blocklist_contact"),
            Self::StartAnotherWorkflow => write!(f, "start_another_workflow"),
            Self::GoToStep => write!(f, "go_to_step"),
            Self::PercentageSplit => write!(f, "percentage_split"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
