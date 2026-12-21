pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TextValueFilter {
    pub r#type: String,
    pub operator: TextValueOperator,
    #[serde(default)]
    pub values: Vec<String>,
}

impl TextValueFilter {
    pub fn builder() -> TextValueFilterBuilder {
        <TextValueFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TextValueFilterBuilder {
    r#type: Option<String>,
    operator: Option<TextValueOperator>,
    values: Option<Vec<String>>,
}

impl TextValueFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: TextValueOperator) -> Self {
        self.operator = Some(value);
        self
    }

    pub fn values(mut self, value: Vec<String>) -> Self {
        self.values = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TextValueFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](TextValueFilterBuilder::r#type)
    /// - [`operator`](TextValueFilterBuilder::operator)
    /// - [`values`](TextValueFilterBuilder::values)
    pub fn build(self) -> Result<TextValueFilter, BuildError> {
        Ok(TextValueFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            values: self
                .values
                .ok_or_else(|| BuildError::missing_field("values"))?,
        })
    }
}
