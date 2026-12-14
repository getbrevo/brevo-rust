pub use crate::prelude::*;

/// Query parameters for getWorkflowMetrics
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetWorkflowMetricsQueryRequest {
    /// A preset date range ending now. Cannot be combined with `from_date` or `to_date`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_range: Option<GetWorkflowMetricsRequestDateRange>,
    /// Start of a custom date range, `YYYY-MM-DD` or `YYYY-MM-DDThh:mm:ssZ`. Required with `to_date`, and before it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_date: Option<String>,
    /// End of a custom date range, `YYYY-MM-DD` or `YYYY-MM-DDThh:mm:ssZ`. Required with `from_date`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_date: Option<String>,
    /// `steps` adds the `steps` array to the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<String>,
}

impl GetWorkflowMetricsQueryRequest {
    pub fn builder() -> GetWorkflowMetricsQueryRequestBuilder {
        <GetWorkflowMetricsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetWorkflowMetricsQueryRequestBuilder {
    date_range: Option<GetWorkflowMetricsRequestDateRange>,
    from_date: Option<String>,
    to_date: Option<String>,
    include: Option<String>,
}

impl GetWorkflowMetricsQueryRequestBuilder {
    pub fn date_range(mut self, value: GetWorkflowMetricsRequestDateRange) -> Self {
        self.date_range = Some(value);
        self
    }

    pub fn from_date(mut self, value: impl Into<String>) -> Self {
        self.from_date = Some(value.into());
        self
    }

    pub fn to_date(mut self, value: impl Into<String>) -> Self {
        self.to_date = Some(value.into());
        self
    }

    pub fn include(mut self, value: impl Into<String>) -> Self {
        self.include = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetWorkflowMetricsQueryRequest`].
    pub fn build(self) -> Result<GetWorkflowMetricsQueryRequest, BuildError> {
        Ok(GetWorkflowMetricsQueryRequest {
            date_range: self.date_range,
            from_date: self.from_date,
            to_date: self.to_date,
            include: self.include,
        })
    }
}
