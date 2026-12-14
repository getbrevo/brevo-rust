pub use crate::prelude::*;

/// - `mobile`: an `@media` rule for a screen size or device (`max-width`, `orientation`, ...). Not supported yet: the mobile layout is not kept.
/// - `dark-mode`: an `@media (prefers-color-scheme: dark)` rule, or an Outlook.com dark mode selector (`[data-ogsc]`, `[data-ogsb]`). Not supported yet: the dark mode colours are not kept.
/// - `pseudo-class`: a rule for a state or a part of an element (`:hover`, `:focus`, `::before`, ...). Usually nothing to do.
/// - `font`: an `@font-face` or `@import` rule. Usually nothing to do: the design uses the editor's fonts.
/// - `other-at-rule`: any other `@` rule (`@keyframes`, `@supports`, `@page`, an `@media` for print or every screen).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateTemplateResponseConversionNotKeptStyleRulesNotCopiedItemReason {
    Mobile,
    DarkMode,
    PseudoClass,
    Font,
    OtherAtRule,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CreateTemplateResponseConversionNotKeptStyleRulesNotCopiedItemReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Mobile => serializer.serialize_str("mobile"),
            Self::DarkMode => serializer.serialize_str("dark-mode"),
            Self::PseudoClass => serializer.serialize_str("pseudo-class"),
            Self::Font => serializer.serialize_str("font"),
            Self::OtherAtRule => serializer.serialize_str("other-at-rule"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de>
    for CreateTemplateResponseConversionNotKeptStyleRulesNotCopiedItemReason
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "mobile" => Ok(Self::Mobile),
            "dark-mode" => Ok(Self::DarkMode),
            "pseudo-class" => Ok(Self::PseudoClass),
            "font" => Ok(Self::Font),
            "other-at-rule" => Ok(Self::OtherAtRule),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CreateTemplateResponseConversionNotKeptStyleRulesNotCopiedItemReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mobile => write!(f, "mobile"),
            Self::DarkMode => write!(f, "dark-mode"),
            Self::PseudoClass => write!(f, "pseudo-class"),
            Self::Font => write!(f, "font"),
            Self::OtherAtRule => write!(f, "other-at-rule"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
