pub use crate::prelude::*;

/// Locale of the editor for this template. Defaults to `en`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateTemplateRequestLocale {
    En,
    Fr,
    De,
    It,
    Pt,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateTemplateRequestLocale {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::En => serializer.serialize_str("en"),
            Self::Fr => serializer.serialize_str("fr"),
            Self::De => serializer.serialize_str("de"),
            Self::It => serializer.serialize_str("it"),
            Self::Pt => serializer.serialize_str("pt"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateTemplateRequestLocale {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "en" => Ok(Self::En),
            "fr" => Ok(Self::Fr),
            "de" => Ok(Self::De),
            "it" => Ok(Self::It),
            "pt" => Ok(Self::Pt),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateTemplateRequestLocale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::En => write!(f, "en"),
            Self::Fr => write!(f, "fr"),
            Self::De => write!(f, "de"),
            Self::It => write!(f, "it"),
            Self::Pt => write!(f, "pt"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
