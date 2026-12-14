pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutomationWorkflowMetrics {
    /// ID of the automation workflow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// Name of the automation workflow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Current status of the workflow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AutomationWorkflowMetricsStatus>,
    /// The date range the metrics cover
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_range: Option<AutomationWorkflowMetricsDateRange>,
    /// Contacts over the date range, except `active_now`, which is a snapshot
    #[serde(skip_serializing_if = "Option::is_none")]
    pub throughput: Option<AutomationWorkflowMetricsThroughput>,
    /// Conversion events attributed to the workflow's message steps, each summed over the steps. `null` when the workflow has no conversion data, or conversion tracking is not enabled for the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversions: Option<AutomationWorkflowMetricsConversions>,
    /// Message metrics summed per channel, keyed by channel (`email`, `sms`, `whatsapp`, `push`). Only the channels the workflow sends through are present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<HashMap<String, AutomationChannelMetrics>>,
    /// Only with `include=steps`. Every step of the workflow, in order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<AutomationWorkflowMetricsStepsItem>>,
}

impl AutomationWorkflowMetrics {
    pub fn builder() -> AutomationWorkflowMetricsBuilder {
        <AutomationWorkflowMetricsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowMetricsBuilder {
    id: Option<i64>,
    name: Option<String>,
    status: Option<AutomationWorkflowMetricsStatus>,
    date_range: Option<AutomationWorkflowMetricsDateRange>,
    throughput: Option<AutomationWorkflowMetricsThroughput>,
    conversions: Option<AutomationWorkflowMetricsConversions>,
    channels: Option<HashMap<String, AutomationChannelMetrics>>,
    steps: Option<Vec<AutomationWorkflowMetricsStepsItem>>,
}

impl AutomationWorkflowMetricsBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn status(mut self, value: AutomationWorkflowMetricsStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn date_range(mut self, value: AutomationWorkflowMetricsDateRange) -> Self {
        self.date_range = Some(value);
        self
    }

    pub fn throughput(mut self, value: AutomationWorkflowMetricsThroughput) -> Self {
        self.throughput = Some(value);
        self
    }

    pub fn conversions(mut self, value: AutomationWorkflowMetricsConversions) -> Self {
        self.conversions = Some(value);
        self
    }

    pub fn channels(mut self, value: HashMap<String, AutomationChannelMetrics>) -> Self {
        self.channels = Some(value);
        self
    }

    pub fn steps(mut self, value: Vec<AutomationWorkflowMetricsStepsItem>) -> Self {
        self.steps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowMetrics`].
    pub fn build(self) -> Result<AutomationWorkflowMetrics, BuildError> {
        Ok(AutomationWorkflowMetrics {
            id: self.id,
            name: self.name,
            status: self.status,
            date_range: self.date_range,
            throughput: self.throughput,
            conversions: self.conversions,
            channels: self.channels,
            steps: self.steps,
        })
    }
}
