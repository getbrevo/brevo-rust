pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BooleanEqualsFilter {
    pub r#type: String,
    pub operator: String,
    #[serde(default)]
    pub value: bool,
}

impl BooleanEqualsFilter {
    pub fn builder() -> BooleanEqualsFilterBuilder {
        <BooleanEqualsFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BooleanEqualsFilterBuilder {
    r#type: Option<String>,
    operator: Option<String>,
    value: Option<bool>,
}

impl BooleanEqualsFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: impl Into<String>) -> Self {
        self.operator = Some(value.into());
        self
    }

    pub fn value(mut self, value: bool) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BooleanEqualsFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](BooleanEqualsFilterBuilder::r#type)
    /// - [`operator`](BooleanEqualsFilterBuilder::operator)
    /// - [`value`](BooleanEqualsFilterBuilder::value)
    pub fn build(self) -> Result<BooleanEqualsFilter, BuildError> {
        Ok(BooleanEqualsFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
