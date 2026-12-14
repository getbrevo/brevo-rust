pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateTemplateResponseConversionNormalizerChangesItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// Path to the element in the HTML
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#where: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub what: Option<String>,
    /// Present and true when the rewrite removed content
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropped: Option<bool>,
}

impl CreateTemplateResponseConversionNormalizerChangesItem {
    pub fn builder() -> CreateTemplateResponseConversionNormalizerChangesItemBuilder {
        <CreateTemplateResponseConversionNormalizerChangesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateTemplateResponseConversionNormalizerChangesItemBuilder {
    rule: Option<String>,
    r#where: Option<String>,
    what: Option<String>,
    dropped: Option<bool>,
}

impl CreateTemplateResponseConversionNormalizerChangesItemBuilder {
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

    pub fn dropped(mut self, value: bool) -> Self {
        self.dropped = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateTemplateResponseConversionNormalizerChangesItem`].
    pub fn build(
        self,
    ) -> Result<CreateTemplateResponseConversionNormalizerChangesItem, BuildError> {
        Ok(CreateTemplateResponseConversionNormalizerChangesItem {
            rule: self.rule,
            r#where: self.r#where,
            what: self.what,
            dropped: self.dropped,
        })
    }
}
