pub use crate::prelude::*;

/// anniversary only. Required with before_the_date and after_the_date, not used with same_day.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ValidateWorkflowRequestTriggersItemOffset {
    /// How many units before or after the date
    #[serde(default)]
    pub duration: i64,
    /// Unit of duration
    pub unit: ValidateWorkflowRequestTriggersItemOffsetUnit,
}

impl ValidateWorkflowRequestTriggersItemOffset {
    pub fn builder() -> ValidateWorkflowRequestTriggersItemOffsetBuilder {
        <ValidateWorkflowRequestTriggersItemOffsetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ValidateWorkflowRequestTriggersItemOffsetBuilder {
    duration: Option<i64>,
    unit: Option<ValidateWorkflowRequestTriggersItemOffsetUnit>,
}

impl ValidateWorkflowRequestTriggersItemOffsetBuilder {
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    pub fn unit(mut self, value: ValidateWorkflowRequestTriggersItemOffsetUnit) -> Self {
        self.unit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ValidateWorkflowRequestTriggersItemOffset`].
    /// This method will fail if any of the following fields are not set:
    /// - [`duration`](ValidateWorkflowRequestTriggersItemOffsetBuilder::duration)
    /// - [`unit`](ValidateWorkflowRequestTriggersItemOffsetBuilder::unit)
    pub fn build(self) -> Result<ValidateWorkflowRequestTriggersItemOffset, BuildError> {
        Ok(ValidateWorkflowRequestTriggersItemOffset {
            duration: self
                .duration
                .ok_or_else(|| BuildError::missing_field("duration"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
        })
    }
}
