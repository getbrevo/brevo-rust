pub use crate::prelude::*;

/// contact_match_one_segment only. The segment, `{"id", "name"}` from `GET /contacts/segments`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateWorkflowRequestTriggersItemSegment {
    /// Segment ID
    #[serde(default)]
    pub id: i64,
    /// Segment name
    #[serde(default)]
    pub name: String,
}

impl UpdateWorkflowRequestTriggersItemSegment {
    pub fn builder() -> UpdateWorkflowRequestTriggersItemSegmentBuilder {
        <UpdateWorkflowRequestTriggersItemSegmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWorkflowRequestTriggersItemSegmentBuilder {
    id: Option<i64>,
    name: Option<String>,
}

impl UpdateWorkflowRequestTriggersItemSegmentBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateWorkflowRequestTriggersItemSegment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UpdateWorkflowRequestTriggersItemSegmentBuilder::id)
    /// - [`name`](UpdateWorkflowRequestTriggersItemSegmentBuilder::name)
    pub fn build(self) -> Result<UpdateWorkflowRequestTriggersItemSegment, BuildError> {
        Ok(UpdateWorkflowRequestTriggersItemSegment {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
