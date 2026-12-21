pub use crate::prelude::*;

/// Email activity. `performed: false` is allowed for sent, received, opened and clicked.
///
/// | Value | Meaning |
/// |---|---|
/// | `sent` | Email was sent |
/// | `received` | Email was delivered |
/// | `opened` | Email was opened |
/// | `clicked` | A link was clicked |
/// | `unsubscribed` | Unsubscribed via the email |
/// | `hardBounced` | Hard bounce |
/// | `softBounced` | Soft bounce |
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EmailActivity {
    Sent,
    Received,
    Opened,
    Clicked,
    Unsubscribed,
    HardBounced,
    SoftBounced,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EmailActivity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Sent => serializer.serialize_str("sent"),
            Self::Received => serializer.serialize_str("received"),
            Self::Opened => serializer.serialize_str("opened"),
            Self::Clicked => serializer.serialize_str("clicked"),
            Self::Unsubscribed => serializer.serialize_str("unsubscribed"),
            Self::HardBounced => serializer.serialize_str("hardBounced"),
            Self::SoftBounced => serializer.serialize_str("softBounced"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EmailActivity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "sent" => Ok(Self::Sent),
            "received" => Ok(Self::Received),
            "opened" => Ok(Self::Opened),
            "clicked" => Ok(Self::Clicked),
            "unsubscribed" => Ok(Self::Unsubscribed),
            "hardBounced" => Ok(Self::HardBounced),
            "softBounced" => Ok(Self::SoftBounced),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EmailActivity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sent => write!(f, "sent"),
            Self::Received => write!(f, "received"),
            Self::Opened => write!(f, "opened"),
            Self::Clicked => write!(f, "clicked"),
            Self::Unsubscribed => write!(f, "unsubscribed"),
            Self::HardBounced => write!(f, "hardBounced"),
            Self::SoftBounced => write!(f, "softBounced"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
