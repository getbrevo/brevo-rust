pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentCreated {
    #[serde(default)]
    pub id: i64,
}

impl SegmentCreated {
    pub fn builder() -> SegmentCreatedBuilder {
        <SegmentCreatedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentCreatedBuilder {
    id: Option<i64>,
}

impl SegmentCreatedBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentCreated`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SegmentCreatedBuilder::id)
    pub fn build(self) -> Result<SegmentCreated, BuildError> {
        Ok(SegmentCreated {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
