pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetBrandResponseBrandingFontsItemRole {
    Paragraph,
    Headings,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetBrandResponseBrandingFontsItemRole {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Paragraph => serializer.serialize_str("paragraph"),
            Self::Headings => serializer.serialize_str("headings"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetBrandResponseBrandingFontsItemRole {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "paragraph" => Ok(Self::Paragraph),
            "headings" => Ok(Self::Headings),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetBrandResponseBrandingFontsItemRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Paragraph => write!(f, "paragraph"),
            Self::Headings => write!(f, "headings"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
