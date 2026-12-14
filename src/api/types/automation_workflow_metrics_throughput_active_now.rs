pub use crate::prelude::*;

/// Contacts in the workflow when the request was served
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowMetricsThroughputActiveNow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// When the count was taken
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
}

impl AutomationWorkflowMetricsThroughputActiveNow {
    pub fn builder() -> AutomationWorkflowMetricsThroughputActiveNowBuilder {
        <AutomationWorkflowMetricsThroughputActiveNowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowMetricsThroughputActiveNowBuilder {
    count: Option<i64>,
    as_of: Option<String>,
}

impl AutomationWorkflowMetricsThroughputActiveNowBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn as_of(mut self, value: impl Into<String>) -> Self {
        self.as_of = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowMetricsThroughputActiveNow`].
    pub fn build(self) -> Result<AutomationWorkflowMetricsThroughputActiveNow, BuildError> {
        Ok(AutomationWorkflowMetricsThroughputActiveNow {
            count: self.count,
            as_of: self.as_of,
        })
    }
}
