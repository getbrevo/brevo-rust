pub use crate::prelude::*;

/// WhatsApp campaign activity. `performed: false` is allowed for sent, received and opened.
///
/// | Value | Meaning |
/// |---|---|
/// | `sent` | Message was sent |
/// | `received` | Message was delivered |
/// | `opened` | Message was read |
/// | `unsubscribed` | Unsubscribed via WhatsApp |
/// | `replied` | Contact replied |
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WhatsappActivity {
    Sent,
    Received,
    Opened,
    Unsubscribed,
    Replied,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WhatsappActivity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Sent => serializer.serialize_str("sent"),
            Self::Received => serializer.serialize_str("received"),
            Self::Opened => serializer.serialize_str("opened"),
            Self::Unsubscribed => serializer.serialize_str("unsubscribed"),
            Self::Replied => serializer.serialize_str("replied"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WhatsappActivity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "sent" => Ok(Self::Sent),
            "received" => Ok(Self::Received),
            "opened" => Ok(Self::Opened),
            "unsubscribed" => Ok(Self::Unsubscribed),
            "replied" => Ok(Self::Replied),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WhatsappActivity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sent => write!(f, "sent"),
            Self::Received => write!(f, "received"),
            Self::Opened => write!(f, "opened"),
            Self::Unsubscribed => write!(f, "unsubscribed"),
            Self::Replied => write!(f, "replied"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
