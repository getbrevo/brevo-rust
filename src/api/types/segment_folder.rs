pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentFolder {
    #[serde(default)]
    pub id: SegmentFolderId,
    #[serde(default)]
    pub name: String,
    /// `true` for the account's default folder, where a segment goes when create gets no `segmentFolderId`. Every account has exactly one.
    #[serde(rename = "isDefault")]
    #[serde(default)]
    pub is_default: bool,
    /// Number of segments in the folder. The default folder also counts segments whose folder is missing or was deleted.
    #[serde(rename = "segmentCount")]
    #[serde(default)]
    pub segment_count: i64,
}

impl SegmentFolder {
    pub fn builder() -> SegmentFolderBuilder {
        <SegmentFolderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentFolderBuilder {
    id: Option<SegmentFolderId>,
    name: Option<String>,
    is_default: Option<bool>,
    segment_count: Option<i64>,
}

impl SegmentFolderBuilder {
    pub fn id(mut self, value: SegmentFolderId) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn is_default(mut self, value: bool) -> Self {
        self.is_default = Some(value);
        self
    }

    pub fn segment_count(mut self, value: i64) -> Self {
        self.segment_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentFolder`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SegmentFolderBuilder::id)
    /// - [`name`](SegmentFolderBuilder::name)
    /// - [`is_default`](SegmentFolderBuilder::is_default)
    /// - [`segment_count`](SegmentFolderBuilder::segment_count)
    pub fn build(self) -> Result<SegmentFolder, BuildError> {
        Ok(SegmentFolder {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            is_default: self
                .is_default
                .ok_or_else(|| BuildError::missing_field("is_default"))?,
            segment_count: self
                .segment_count
                .ok_or_else(|| BuildError::missing_field("segment_count"))?,
        })
    }
}
