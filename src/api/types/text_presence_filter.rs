pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TextPresenceFilter {
    pub r#type: String,
    pub operator: PresenceOperator,
}

impl TextPresenceFilter {
    pub fn builder() -> TextPresenceFilterBuilder {
        <TextPresenceFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TextPresenceFilterBuilder {
    r#type: Option<String>,
    operator: Option<PresenceOperator>,
}

impl TextPresenceFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: PresenceOperator) -> Self {
        self.operator = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TextPresenceFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](TextPresenceFilterBuilder::r#type)
    /// - [`operator`](TextPresenceFilterBuilder::operator)
    pub fn build(self) -> Result<TextPresenceFilter, BuildError> {
        Ok(TextPresenceFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
        })
    }
}
