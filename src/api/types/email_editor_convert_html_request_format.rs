pub use crate::prelude::*;

/// Shape of `design` in the response. `json` (default) returns an object that can be passed unmodified as `newsletterContent` to `POST /smtp/template/user-templates` or `PUT /smtp/template/user-templates/{templateId}`. `yaml` returns the same design as a YAML string, easier to read but not accepted by those endpoints. To save HTML as a template, send it as `html` to those endpoints instead of copying `design`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConvertHtmlRequestFormat {
    Json,
    Yaml,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ConvertHtmlRequestFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Json => serializer.serialize_str("json"),
            Self::Yaml => serializer.serialize_str("yaml"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ConvertHtmlRequestFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "json" => Ok(Self::Json),
            "yaml" => Ok(Self::Yaml),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ConvertHtmlRequestFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json => write!(f, "json"),
            Self::Yaml => write!(f, "yaml"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
