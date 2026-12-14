pub use crate::prelude::*;

/// Conversion events attributed to the workflow's message steps, each summed over the steps. `null` when the workflow has no conversion data, or conversion tracking is not enabled for the account.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutomationWorkflowMetricsConversions {
    /// Currency of `revenue`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<AutomationWorkflowMetricsConversionsEventsItem>>,
}

impl AutomationWorkflowMetricsConversions {
    pub fn builder() -> AutomationWorkflowMetricsConversionsBuilder {
        <AutomationWorkflowMetricsConversionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowMetricsConversionsBuilder {
    currency: Option<String>,
    events: Option<Vec<AutomationWorkflowMetricsConversionsEventsItem>>,
}

impl AutomationWorkflowMetricsConversionsBuilder {
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn events(mut self, value: Vec<AutomationWorkflowMetricsConversionsEventsItem>) -> Self {
        self.events = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowMetricsConversions`].
    pub fn build(self) -> Result<AutomationWorkflowMetricsConversions, BuildError> {
        Ok(AutomationWorkflowMetricsConversions {
            currency: self.currency,
            events: self.events,
        })
    }
}
