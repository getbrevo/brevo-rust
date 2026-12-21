pub use crate::prelude::*;

/// Inclusive; `min` must be lower than `max`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NumberBetweenFilter {
    pub r#type: String,
    pub operator: String,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub min: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub max: f64,
}

impl NumberBetweenFilter {
    pub fn builder() -> NumberBetweenFilterBuilder {
        <NumberBetweenFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NumberBetweenFilterBuilder {
    r#type: Option<String>,
    operator: Option<String>,
    min: Option<f64>,
    max: Option<f64>,
}

impl NumberBetweenFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: impl Into<String>) -> Self {
        self.operator = Some(value.into());
        self
    }

    pub fn min(mut self, value: f64) -> Self {
        self.min = Some(value);
        self
    }

    pub fn max(mut self, value: f64) -> Self {
        self.max = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NumberBetweenFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](NumberBetweenFilterBuilder::r#type)
    /// - [`operator`](NumberBetweenFilterBuilder::operator)
    /// - [`min`](NumberBetweenFilterBuilder::min)
    /// - [`max`](NumberBetweenFilterBuilder::max)
    pub fn build(self) -> Result<NumberBetweenFilter, BuildError> {
        Ok(NumberBetweenFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            min: self.min.ok_or_else(|| BuildError::missing_field("min"))?,
            max: self.max.ok_or_else(|| BuildError::missing_field("max"))?,
        })
    }
}
