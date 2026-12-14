pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutomationWorkflowMetricsStepsItem {
    /// ID of the step
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// Type of the step
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Channel of a message step (`email`, `sms`, `whatsapp` or `push`), `null` otherwise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    /// Contacts that went through the step over the date range
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contacts: Option<i64>,
    /// Message metrics of a message step, `null` otherwise
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<AutomationChannelMetrics>,
}

impl AutomationWorkflowMetricsStepsItem {
    pub fn builder() -> AutomationWorkflowMetricsStepsItemBuilder {
        <AutomationWorkflowMetricsStepsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowMetricsStepsItemBuilder {
    id: Option<i64>,
    r#type: Option<String>,
    channel: Option<String>,
    contacts: Option<i64>,
    metrics: Option<AutomationChannelMetrics>,
}

impl AutomationWorkflowMetricsStepsItemBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn channel(mut self, value: impl Into<String>) -> Self {
        self.channel = Some(value.into());
        self
    }

    pub fn contacts(mut self, value: i64) -> Self {
        self.contacts = Some(value);
        self
    }

    pub fn metrics(mut self, value: AutomationChannelMetrics) -> Self {
        self.metrics = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowMetricsStepsItem`].
    pub fn build(self) -> Result<AutomationWorkflowMetricsStepsItem, BuildError> {
        Ok(AutomationWorkflowMetricsStepsItem {
            id: self.id,
            r#type: self.r#type,
            channel: self.channel,
            contacts: self.contacts,
            metrics: self.metrics,
        })
    }
}
