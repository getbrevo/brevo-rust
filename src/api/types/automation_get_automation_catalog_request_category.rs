pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetAutomationCatalogRequestCategory {
    Contacts,
    Messaging,
    Forms,
    Ecommerce,
    Email,
    Whatsapp,
    Webhooks,
    Automations,
    Conversations,
    Wallet,
    Deals,
    Meetings,
    Quote,
    Loyalty,
    Phone,
    Website,
    Payment,
    Push,
    Product,
    Custom,
    Conditions,
    Crm,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetAutomationCatalogRequestCategory {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Contacts => serializer.serialize_str("contacts"),
            Self::Messaging => serializer.serialize_str("messaging"),
            Self::Forms => serializer.serialize_str("forms"),
            Self::Ecommerce => serializer.serialize_str("ecommerce"),
            Self::Email => serializer.serialize_str("email"),
            Self::Whatsapp => serializer.serialize_str("whatsapp"),
            Self::Webhooks => serializer.serialize_str("webhooks"),
            Self::Automations => serializer.serialize_str("automations"),
            Self::Conversations => serializer.serialize_str("conversations"),
            Self::Wallet => serializer.serialize_str("wallet"),
            Self::Deals => serializer.serialize_str("deals"),
            Self::Meetings => serializer.serialize_str("meetings"),
            Self::Quote => serializer.serialize_str("quote"),
            Self::Loyalty => serializer.serialize_str("loyalty"),
            Self::Phone => serializer.serialize_str("phone"),
            Self::Website => serializer.serialize_str("website"),
            Self::Payment => serializer.serialize_str("payment"),
            Self::Push => serializer.serialize_str("push"),
            Self::Product => serializer.serialize_str("product"),
            Self::Custom => serializer.serialize_str("custom"),
            Self::Conditions => serializer.serialize_str("conditions"),
            Self::Crm => serializer.serialize_str("crm"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetAutomationCatalogRequestCategory {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "contacts" => Ok(Self::Contacts),
            "messaging" => Ok(Self::Messaging),
            "forms" => Ok(Self::Forms),
            "ecommerce" => Ok(Self::Ecommerce),
            "email" => Ok(Self::Email),
            "whatsapp" => Ok(Self::Whatsapp),
            "webhooks" => Ok(Self::Webhooks),
            "automations" => Ok(Self::Automations),
            "conversations" => Ok(Self::Conversations),
            "wallet" => Ok(Self::Wallet),
            "deals" => Ok(Self::Deals),
            "meetings" => Ok(Self::Meetings),
            "quote" => Ok(Self::Quote),
            "loyalty" => Ok(Self::Loyalty),
            "phone" => Ok(Self::Phone),
            "website" => Ok(Self::Website),
            "payment" => Ok(Self::Payment),
            "push" => Ok(Self::Push),
            "product" => Ok(Self::Product),
            "custom" => Ok(Self::Custom),
            "conditions" => Ok(Self::Conditions),
            "crm" => Ok(Self::Crm),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetAutomationCatalogRequestCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Contacts => write!(f, "contacts"),
            Self::Messaging => write!(f, "messaging"),
            Self::Forms => write!(f, "forms"),
            Self::Ecommerce => write!(f, "ecommerce"),
            Self::Email => write!(f, "email"),
            Self::Whatsapp => write!(f, "whatsapp"),
            Self::Webhooks => write!(f, "webhooks"),
            Self::Automations => write!(f, "automations"),
            Self::Conversations => write!(f, "conversations"),
            Self::Wallet => write!(f, "wallet"),
            Self::Deals => write!(f, "deals"),
            Self::Meetings => write!(f, "meetings"),
            Self::Quote => write!(f, "quote"),
            Self::Loyalty => write!(f, "loyalty"),
            Self::Phone => write!(f, "phone"),
            Self::Website => write!(f, "website"),
            Self::Payment => write!(f, "payment"),
            Self::Push => write!(f, "push"),
            Self::Product => write!(f, "product"),
            Self::Custom => write!(f, "custom"),
            Self::Conditions => write!(f, "conditions"),
            Self::Crm => write!(f, "crm"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
