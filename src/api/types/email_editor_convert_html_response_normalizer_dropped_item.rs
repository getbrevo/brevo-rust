pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConvertHtmlResponseNormalizerDroppedItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#where: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub what: Option<String>,
}

impl ConvertHtmlResponseNormalizerDroppedItem {
    pub fn builder() -> ConvertHtmlResponseNormalizerDroppedItemBuilder {
        <ConvertHtmlResponseNormalizerDroppedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConvertHtmlResponseNormalizerDroppedItemBuilder {
    rule: Option<String>,
    r#where: Option<String>,
    what: Option<String>,
}

impl ConvertHtmlResponseNormalizerDroppedItemBuilder {
    pub fn rule(mut self, value: impl Into<String>) -> Self {
        self.rule = Some(value.into());
        self
    }

    pub fn r#where(mut self, value: impl Into<String>) -> Self {
        self.r#where = Some(value.into());
        self
    }

    pub fn what(mut self, value: impl Into<String>) -> Self {
        self.what = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConvertHtmlResponseNormalizerDroppedItem`].
    pub fn build(self) -> Result<ConvertHtmlResponseNormalizerDroppedItem, BuildError> {
        Ok(ConvertHtmlResponseNormalizerDroppedItem {
            rule: self.rule,
            r#where: self.r#where,
            what: self.what,
        })
    }
}
