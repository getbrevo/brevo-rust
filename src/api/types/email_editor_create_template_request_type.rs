pub use crate::prelude::*;

/// Kind of template to create. `template` for a campaign template, `automation_template` for an automation template. Defaults to `automation_template` when omitted.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateTemplateRequestType {
    Template,
    AutomationTemplate,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateTemplateRequestType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Template => serializer.serialize_str("template"),
            Self::AutomationTemplate => serializer.serialize_str("automation_template"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CreateTemplateRequestType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "template" => Ok(Self::Template),
            "automation_template" => Ok(Self::AutomationTemplate),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateTemplateRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Template => write!(f, "template"),
            Self::AutomationTemplate => write!(f, "automation_template"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
