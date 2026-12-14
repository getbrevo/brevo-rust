pub use crate::prelude::*;

/// Trigger type, as listed by `GET /automation/catalog`
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ValidateWorkflowRequestTriggersItemType {
    AddedToLists,
    OrderCreated,
    CartUpdated,
    CustomEvent,
    ContactMatchOneSegment,
    Anniversary,
    PageVisited,
    RemovedFromLists,
    ManualTrigger,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ValidateWorkflowRequestTriggersItemType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AddedToLists => serializer.serialize_str("added_to_lists"),
            Self::OrderCreated => serializer.serialize_str("order_created"),
            Self::CartUpdated => serializer.serialize_str("cart_updated"),
            Self::CustomEvent => serializer.serialize_str("custom_event"),
            Self::ContactMatchOneSegment => serializer.serialize_str("contact_match_one_segment"),
            Self::Anniversary => serializer.serialize_str("anniversary"),
            Self::PageVisited => serializer.serialize_str("page_visited"),
            Self::RemovedFromLists => serializer.serialize_str("removed_from_lists"),
            Self::ManualTrigger => serializer.serialize_str("manual_trigger"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ValidateWorkflowRequestTriggersItemType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "added_to_lists" => Ok(Self::AddedToLists),
            "order_created" => Ok(Self::OrderCreated),
            "cart_updated" => Ok(Self::CartUpdated),
            "custom_event" => Ok(Self::CustomEvent),
            "contact_match_one_segment" => Ok(Self::ContactMatchOneSegment),
            "anniversary" => Ok(Self::Anniversary),
            "page_visited" => Ok(Self::PageVisited),
            "removed_from_lists" => Ok(Self::RemovedFromLists),
            "manual_trigger" => Ok(Self::ManualTrigger),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ValidateWorkflowRequestTriggersItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AddedToLists => write!(f, "added_to_lists"),
            Self::OrderCreated => write!(f, "order_created"),
            Self::CartUpdated => write!(f, "cart_updated"),
            Self::CustomEvent => write!(f, "custom_event"),
            Self::ContactMatchOneSegment => write!(f, "contact_match_one_segment"),
            Self::Anniversary => write!(f, "anniversary"),
            Self::PageVisited => write!(f, "page_visited"),
            Self::RemovedFromLists => write!(f, "removed_from_lists"),
            Self::ManualTrigger => write!(f, "manual_trigger"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
