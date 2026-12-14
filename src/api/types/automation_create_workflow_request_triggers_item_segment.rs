pub use crate::prelude::*;

/// contact_match_one_segment only. The segment, `{"id", "name"}` from `GET /contacts/segments`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateWorkflowRequestTriggersItemSegment {
    /// Segment ID
    #[serde(default)]
    pub id: i64,
    /// Segment name
    #[serde(default)]
    pub name: String,
}

impl CreateWorkflowRequestTriggersItemSegment {
    pub fn builder() -> CreateWorkflowRequestTriggersItemSegmentBuilder {
        <CreateWorkflowRequestTriggersItemSegmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWorkflowRequestTriggersItemSegmentBuilder {
    id: Option<i64>,
    name: Option<String>,
}

impl CreateWorkflowRequestTriggersItemSegmentBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateWorkflowRequestTriggersItemSegment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateWorkflowRequestTriggersItemSegmentBuilder::id)
    /// - [`name`](CreateWorkflowRequestTriggersItemSegmentBuilder::name)
    pub fn build(self) -> Result<CreateWorkflowRequestTriggersItemSegment, BuildError> {
        Ok(CreateWorkflowRequestTriggersItemSegment {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
