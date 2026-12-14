pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateTemplateResponseConversionNormalizerDroppedItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#where: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub what: Option<String>,
}

impl CreateTemplateResponseConversionNormalizerDroppedItem {
    pub fn builder() -> CreateTemplateResponseConversionNormalizerDroppedItemBuilder {
        <CreateTemplateResponseConversionNormalizerDroppedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateTemplateResponseConversionNormalizerDroppedItemBuilder {
    rule: Option<String>,
    r#where: Option<String>,
    what: Option<String>,
}

impl CreateTemplateResponseConversionNormalizerDroppedItemBuilder {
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

    /// Consumes the builder and constructs a [`CreateTemplateResponseConversionNormalizerDroppedItem`].
    pub fn build(
        self,
    ) -> Result<CreateTemplateResponseConversionNormalizerDroppedItem, BuildError> {
        Ok(CreateTemplateResponseConversionNormalizerDroppedItem {
            rule: self.rule,
            r#where: self.r#where,
            what: self.what,
        })
    }
}
