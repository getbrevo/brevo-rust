pub use crate::prelude::*;

/// contact_match_one_segment only. The segment, `{"id", "name"}` from `GET /contacts/segments`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ValidateWorkflowRequestTriggersItemSegment {
    /// Segment ID
    #[serde(default)]
    pub id: i64,
    /// Segment name
    #[serde(default)]
    pub name: String,
}

impl ValidateWorkflowRequestTriggersItemSegment {
    pub fn builder() -> ValidateWorkflowRequestTriggersItemSegmentBuilder {
        <ValidateWorkflowRequestTriggersItemSegmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ValidateWorkflowRequestTriggersItemSegmentBuilder {
    id: Option<i64>,
    name: Option<String>,
}

impl ValidateWorkflowRequestTriggersItemSegmentBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ValidateWorkflowRequestTriggersItemSegment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ValidateWorkflowRequestTriggersItemSegmentBuilder::id)
    /// - [`name`](ValidateWorkflowRequestTriggersItemSegmentBuilder::name)
    pub fn build(self) -> Result<ValidateWorkflowRequestTriggersItemSegment, BuildError> {
        Ok(ValidateWorkflowRequestTriggersItemSegment {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
