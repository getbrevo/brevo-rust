pub use crate::prelude::*;

/// anniversary only. Required with before_the_date and after_the_date, not used with same_day.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateWorkflowRequestTriggersItemOffset {
    /// How many units before or after the date
    #[serde(default)]
    pub duration: i64,
    /// Unit of duration
    pub unit: CreateWorkflowRequestTriggersItemOffsetUnit,
}

impl CreateWorkflowRequestTriggersItemOffset {
    pub fn builder() -> CreateWorkflowRequestTriggersItemOffsetBuilder {
        <CreateWorkflowRequestTriggersItemOffsetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWorkflowRequestTriggersItemOffsetBuilder {
    duration: Option<i64>,
    unit: Option<CreateWorkflowRequestTriggersItemOffsetUnit>,
}

impl CreateWorkflowRequestTriggersItemOffsetBuilder {
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    pub fn unit(mut self, value: CreateWorkflowRequestTriggersItemOffsetUnit) -> Self {
        self.unit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateWorkflowRequestTriggersItemOffset`].
    /// This method will fail if any of the following fields are not set:
    /// - [`duration`](CreateWorkflowRequestTriggersItemOffsetBuilder::duration)
    /// - [`unit`](CreateWorkflowRequestTriggersItemOffsetBuilder::unit)
    pub fn build(self) -> Result<CreateWorkflowRequestTriggersItemOffset, BuildError> {
        Ok(CreateWorkflowRequestTriggersItemOffset {
            duration: self
                .duration
                .ok_or_else(|| BuildError::missing_field("duration"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
        })
    }
}
