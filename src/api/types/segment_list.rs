pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentList {
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub segments: Vec<Segment>,
}

impl SegmentList {
    pub fn builder() -> SegmentListBuilder {
        <SegmentListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentListBuilder {
    count: Option<i64>,
    segments: Option<Vec<Segment>>,
}

impl SegmentListBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn segments(mut self, value: Vec<Segment>) -> Self {
        self.segments = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](SegmentListBuilder::count)
    /// - [`segments`](SegmentListBuilder::segments)
    pub fn build(self) -> Result<SegmentList, BuildError> {
        Ok(SegmentList {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            segments: self
                .segments
                .ok_or_else(|| BuildError::missing_field("segments"))?,
        })
    }
}
