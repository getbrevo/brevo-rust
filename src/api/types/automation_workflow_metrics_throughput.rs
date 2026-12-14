pub use crate::prelude::*;

/// Contacts over the date range, except `active_now`, which is a snapshot
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowMetricsThroughput {
    /// Contacts that started the workflow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started: Option<i64>,
    /// Contacts that reached the end of the workflow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished: Option<i64>,
    /// Contacts that left the workflow before its end
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspended: Option<i64>,
    /// Contacts in the workflow when the request was served
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_now: Option<AutomationWorkflowMetricsThroughputActiveNow>,
    /// Contacts that started the workflow through the triggers it has now, and through triggers that were deleted since
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_breakdown: Option<AutomationWorkflowMetricsThroughputEntryBreakdown>,
}

impl AutomationWorkflowMetricsThroughput {
    pub fn builder() -> AutomationWorkflowMetricsThroughputBuilder {
        <AutomationWorkflowMetricsThroughputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowMetricsThroughputBuilder {
    started: Option<i64>,
    finished: Option<i64>,
    suspended: Option<i64>,
    active_now: Option<AutomationWorkflowMetricsThroughputActiveNow>,
    entry_breakdown: Option<AutomationWorkflowMetricsThroughputEntryBreakdown>,
}

impl AutomationWorkflowMetricsThroughputBuilder {
    pub fn started(mut self, value: i64) -> Self {
        self.started = Some(value);
        self
    }

    pub fn finished(mut self, value: i64) -> Self {
        self.finished = Some(value);
        self
    }

    pub fn suspended(mut self, value: i64) -> Self {
        self.suspended = Some(value);
        self
    }

    pub fn active_now(mut self, value: AutomationWorkflowMetricsThroughputActiveNow) -> Self {
        self.active_now = Some(value);
        self
    }

    pub fn entry_breakdown(
        mut self,
        value: AutomationWorkflowMetricsThroughputEntryBreakdown,
    ) -> Self {
        self.entry_breakdown = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowMetricsThroughput`].
    pub fn build(self) -> Result<AutomationWorkflowMetricsThroughput, BuildError> {
        Ok(AutomationWorkflowMetricsThroughput {
            started: self.started,
            finished: self.finished,
            suspended: self.suspended,
            active_now: self.active_now,
            entry_breakdown: self.entry_breakdown,
        })
    }
}
