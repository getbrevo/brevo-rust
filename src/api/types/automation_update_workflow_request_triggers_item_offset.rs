pub use crate::prelude::*;

/// anniversary only. Required with before_the_date and after_the_date, not used with same_day.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateWorkflowRequestTriggersItemOffset {
    /// How many units before or after the date
    #[serde(default)]
    pub duration: i64,
    /// Unit of duration
    pub unit: UpdateWorkflowRequestTriggersItemOffsetUnit,
}

impl UpdateWorkflowRequestTriggersItemOffset {
    pub fn builder() -> UpdateWorkflowRequestTriggersItemOffsetBuilder {
        <UpdateWorkflowRequestTriggersItemOffsetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWorkflowRequestTriggersItemOffsetBuilder {
    duration: Option<i64>,
    unit: Option<UpdateWorkflowRequestTriggersItemOffsetUnit>,
}

impl UpdateWorkflowRequestTriggersItemOffsetBuilder {
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    pub fn unit(mut self, value: UpdateWorkflowRequestTriggersItemOffsetUnit) -> Self {
        self.unit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateWorkflowRequestTriggersItemOffset`].
    /// This method will fail if any of the following fields are not set:
    /// - [`duration`](UpdateWorkflowRequestTriggersItemOffsetBuilder::duration)
    /// - [`unit`](UpdateWorkflowRequestTriggersItemOffsetBuilder::unit)
    pub fn build(self) -> Result<UpdateWorkflowRequestTriggersItemOffset, BuildError> {
        Ok(UpdateWorkflowRequestTriggersItemOffset {
            duration: self
                .duration
                .ok_or_else(|| BuildError::missing_field("duration"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
        })
    }
}
