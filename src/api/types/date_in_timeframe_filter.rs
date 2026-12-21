pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DateInTimeframeFilter {
    pub r#type: String,
    pub operator: String,
    pub timeframe: DateTimeframe,
}

impl DateInTimeframeFilter {
    pub fn builder() -> DateInTimeframeFilterBuilder {
        <DateInTimeframeFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DateInTimeframeFilterBuilder {
    r#type: Option<String>,
    operator: Option<String>,
    timeframe: Option<DateTimeframe>,
}

impl DateInTimeframeFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: impl Into<String>) -> Self {
        self.operator = Some(value.into());
        self
    }

    pub fn timeframe(mut self, value: DateTimeframe) -> Self {
        self.timeframe = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DateInTimeframeFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](DateInTimeframeFilterBuilder::r#type)
    /// - [`operator`](DateInTimeframeFilterBuilder::operator)
    /// - [`timeframe`](DateInTimeframeFilterBuilder::timeframe)
    pub fn build(self) -> Result<DateInTimeframeFilter, BuildError> {
        Ok(DateInTimeframeFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            timeframe: self
                .timeframe
                .ok_or_else(|| BuildError::missing_field("timeframe"))?,
        })
    }
}
