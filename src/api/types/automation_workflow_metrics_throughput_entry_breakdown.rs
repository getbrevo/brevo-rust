pub use crate::prelude::*;

/// Contacts that started the workflow through the triggers it has now, and through triggers that were deleted since
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowMetricsThroughputEntryBreakdown {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub through_displayed_triggers: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub through_deleted_triggers: Option<i64>,
}

impl AutomationWorkflowMetricsThroughputEntryBreakdown {
    pub fn builder() -> AutomationWorkflowMetricsThroughputEntryBreakdownBuilder {
        <AutomationWorkflowMetricsThroughputEntryBreakdownBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowMetricsThroughputEntryBreakdownBuilder {
    through_displayed_triggers: Option<i64>,
    through_deleted_triggers: Option<i64>,
}

impl AutomationWorkflowMetricsThroughputEntryBreakdownBuilder {
    pub fn through_displayed_triggers(mut self, value: i64) -> Self {
        self.through_displayed_triggers = Some(value);
        self
    }

    pub fn through_deleted_triggers(mut self, value: i64) -> Self {
        self.through_deleted_triggers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowMetricsThroughputEntryBreakdown`].
    pub fn build(self) -> Result<AutomationWorkflowMetricsThroughputEntryBreakdown, BuildError> {
        Ok(AutomationWorkflowMetricsThroughputEntryBreakdown {
            through_displayed_triggers: self.through_displayed_triggers,
            through_deleted_triggers: self.through_deleted_triggers,
        })
    }
}
