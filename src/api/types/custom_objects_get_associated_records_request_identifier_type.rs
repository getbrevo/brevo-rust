pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetAssociatedRecordsRequestIdentifierType {
    ObjectId,
    ExtId,
    ContactId,
    EmailId,
    PhoneId,
    WhatsappId,
    LandlineNumberId,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetAssociatedRecordsRequestIdentifierType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::ObjectId => serializer.serialize_str("object_id"),
            Self::ExtId => serializer.serialize_str("ext_id"),
            Self::ContactId => serializer.serialize_str("contact_id"),
            Self::EmailId => serializer.serialize_str("email_id"),
            Self::PhoneId => serializer.serialize_str("phone_id"),
            Self::WhatsappId => serializer.serialize_str("whatsapp_id"),
            Self::LandlineNumberId => serializer.serialize_str("landline_number_id"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetAssociatedRecordsRequestIdentifierType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "object_id" => Ok(Self::ObjectId),
            "ext_id" => Ok(Self::ExtId),
            "contact_id" => Ok(Self::ContactId),
            "email_id" => Ok(Self::EmailId),
            "phone_id" => Ok(Self::PhoneId),
            "whatsapp_id" => Ok(Self::WhatsappId),
            "landline_number_id" => Ok(Self::LandlineNumberId),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetAssociatedRecordsRequestIdentifierType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ObjectId => write!(f, "object_id"),
            Self::ExtId => write!(f, "ext_id"),
            Self::ContactId => write!(f, "contact_id"),
            Self::EmailId => write!(f, "email_id"),
            Self::PhoneId => write!(f, "phone_id"),
            Self::WhatsappId => write!(f, "whatsapp_id"),
            Self::LandlineNumberId => write!(f, "landline_number_id"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
