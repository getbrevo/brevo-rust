pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NumberCompareFilter {
    pub r#type: String,
    pub operator: NumberCompareOperator,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub value: f64,
}

impl NumberCompareFilter {
    pub fn builder() -> NumberCompareFilterBuilder {
        <NumberCompareFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NumberCompareFilterBuilder {
    r#type: Option<String>,
    operator: Option<NumberCompareOperator>,
    value: Option<f64>,
}

impl NumberCompareFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: NumberCompareOperator) -> Self {
        self.operator = Some(value);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NumberCompareFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](NumberCompareFilterBuilder::r#type)
    /// - [`operator`](NumberCompareFilterBuilder::operator)
    /// - [`value`](NumberCompareFilterBuilder::value)
    pub fn build(self) -> Result<NumberCompareFilter, BuildError> {
        Ok(NumberCompareFilter {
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
