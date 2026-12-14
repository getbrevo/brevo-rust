pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateTemplateResponseConversionNormalizerRemainingItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#where: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

impl UpdateTemplateResponseConversionNormalizerRemainingItem {
    pub fn builder() -> UpdateTemplateResponseConversionNormalizerRemainingItemBuilder {
        <UpdateTemplateResponseConversionNormalizerRemainingItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTemplateResponseConversionNormalizerRemainingItemBuilder {
    rule: Option<String>,
    r#where: Option<String>,
    problem: Option<String>,
}

impl UpdateTemplateResponseConversionNormalizerRemainingItemBuilder {
    pub fn rule(mut self, value: impl Into<String>) -> Self {
        self.rule = Some(value.into());
        self
    }

    pub fn r#where(mut self, value: impl Into<String>) -> Self {
        self.r#where = Some(value.into());
        self
    }

    pub fn problem(mut self, value: impl Into<String>) -> Self {
        self.problem = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateTemplateResponseConversionNormalizerRemainingItem`].
    pub fn build(
        self,
    ) -> Result<UpdateTemplateResponseConversionNormalizerRemainingItem, BuildError> {
        Ok(UpdateTemplateResponseConversionNormalizerRemainingItem {
            rule: self.rule,
            r#where: self.r#where,
            problem: self.problem,
        })
    }
}
