pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SegmentReplace {
    #[serde(default)]
    pub name: SegmentName,
    #[serde(rename = "segmentFolderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_folder_id: Option<SegmentFolderId>,
    #[serde(default)]
    pub definition: SegmentDefinition,
}

impl SegmentReplace {
    pub fn builder() -> SegmentReplaceBuilder {
        <SegmentReplaceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentReplaceBuilder {
    name: Option<SegmentName>,
    segment_folder_id: Option<SegmentFolderId>,
    definition: Option<SegmentDefinition>,
}

impl SegmentReplaceBuilder {
    pub fn name(mut self, value: SegmentName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn segment_folder_id(mut self, value: SegmentFolderId) -> Self {
        self.segment_folder_id = Some(value);
        self
    }

    pub fn definition(mut self, value: SegmentDefinition) -> Self {
        self.definition = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentReplace`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](SegmentReplaceBuilder::name)
    /// - [`definition`](SegmentReplaceBuilder::definition)
    pub fn build(self) -> Result<SegmentReplace, BuildError> {
        Ok(SegmentReplace {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            segment_folder_id: self.segment_folder_id,
            definition: self
                .definition
                .ok_or_else(|| BuildError::missing_field("definition"))?,
        })
    }
}
