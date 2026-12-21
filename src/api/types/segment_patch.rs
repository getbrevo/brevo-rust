pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<SegmentName>,
    #[serde(rename = "segmentFolderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_folder_id: Option<SegmentFolderId>,
}

impl SegmentPatch {
    pub fn builder() -> SegmentPatchBuilder {
        <SegmentPatchBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentPatchBuilder {
    name: Option<SegmentName>,
    segment_folder_id: Option<SegmentFolderId>,
}

impl SegmentPatchBuilder {
    pub fn name(mut self, value: SegmentName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn segment_folder_id(mut self, value: SegmentFolderId) -> Self {
        self.segment_folder_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentPatch`].
    pub fn build(self) -> Result<SegmentPatch, BuildError> {
        Ok(SegmentPatch {
            name: self.name,
            segment_folder_id: self.segment_folder_id,
        })
    }
}
