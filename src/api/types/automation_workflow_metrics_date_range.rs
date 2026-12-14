pub use crate::prelude::*;

/// The date range the metrics cover
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowMetricsDateRange {
    /// The `date_range` preset used, `custom` for `from_date` and `to_date`, or `all_time` when neither was given
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    /// Start of the range, UTC (`YYYY-MM-DDThh:mm:ssZ`). For `all_time`, 15 minutes before the workflow was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub from: Option<DateTime<FixedOffset>>,
    /// End of the range, UTC. For a preset or `all_time`, when the request was served; for a `to_date` given as a date, 23:59:59 that day.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub to: Option<DateTime<FixedOffset>>,
}

impl AutomationWorkflowMetricsDateRange {
    pub fn builder() -> AutomationWorkflowMetricsDateRangeBuilder {
        <AutomationWorkflowMetricsDateRangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowMetricsDateRangeBuilder {
    period: Option<String>,
    from: Option<DateTime<FixedOffset>>,
    to: Option<DateTime<FixedOffset>>,
}

impl AutomationWorkflowMetricsDateRangeBuilder {
    pub fn period(mut self, value: impl Into<String>) -> Self {
        self.period = Some(value.into());
        self
    }

    pub fn from(mut self, value: DateTime<FixedOffset>) -> Self {
        self.from = Some(value);
        self
    }

    pub fn to(mut self, value: DateTime<FixedOffset>) -> Self {
        self.to = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowMetricsDateRange`].
    pub fn build(self) -> Result<AutomationWorkflowMetricsDateRange, BuildError> {
        Ok(AutomationWorkflowMetricsDateRange {
            period: self.period,
            from: self.from,
            to: self.to,
        })
    }
}
