pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutomationWorkflowMetricsConversionsEventsItem {
    /// ID of the conversion event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// Name of the conversion event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Number of conversions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Revenue of the conversions
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub revenue: Option<f64>,
}

impl AutomationWorkflowMetricsConversionsEventsItem {
    pub fn builder() -> AutomationWorkflowMetricsConversionsEventsItemBuilder {
        <AutomationWorkflowMetricsConversionsEventsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowMetricsConversionsEventsItemBuilder {
    id: Option<i64>,
    name: Option<String>,
    count: Option<i64>,
    revenue: Option<f64>,
}

impl AutomationWorkflowMetricsConversionsEventsItemBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn revenue(mut self, value: f64) -> Self {
        self.revenue = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowMetricsConversionsEventsItem`].
    pub fn build(self) -> Result<AutomationWorkflowMetricsConversionsEventsItem, BuildError> {
        Ok(AutomationWorkflowMetricsConversionsEventsItem {
            id: self.id,
            name: self.name,
            count: self.count,
            revenue: self.revenue,
        })
    }
}
