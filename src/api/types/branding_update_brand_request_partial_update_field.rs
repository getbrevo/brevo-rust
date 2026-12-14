pub use crate::prelude::*;

/// The one part of the kit to change: `logo`, `colors`, `socialMediaLinks` or `fonts`. Only that field is saved and the rest of the kit is kept. Set it whenever only one part changes. Leave it out only to replace the whole kit,: logo, colors and fonts that are not sent are emptied, and social links are removed.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UpdateBrandRequestPartialUpdateField {
    Logo,
    Colors,
    SocialMediaLinks,
    Fonts,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UpdateBrandRequestPartialUpdateField {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Logo => serializer.serialize_str("logo"),
            Self::Colors => serializer.serialize_str("colors"),
            Self::SocialMediaLinks => serializer.serialize_str("socialMediaLinks"),
            Self::Fonts => serializer.serialize_str("fonts"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UpdateBrandRequestPartialUpdateField {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "logo" => Ok(Self::Logo),
            "colors" => Ok(Self::Colors),
            "socialMediaLinks" => Ok(Self::SocialMediaLinks),
            "fonts" => Ok(Self::Fonts),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UpdateBrandRequestPartialUpdateField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Logo => write!(f, "logo"),
            Self::Colors => write!(f, "colors"),
            Self::SocialMediaLinks => write!(f, "socialMediaLinks"),
            Self::Fonts => write!(f, "fonts"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
