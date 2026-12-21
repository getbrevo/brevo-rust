pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentFolderList {
    /// Total number of folders, not of segments.
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub folders: Vec<SegmentFolder>,
}

impl SegmentFolderList {
    pub fn builder() -> SegmentFolderListBuilder {
        <SegmentFolderListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentFolderListBuilder {
    count: Option<i64>,
    folders: Option<Vec<SegmentFolder>>,
}

impl SegmentFolderListBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn folders(mut self, value: Vec<SegmentFolder>) -> Self {
        self.folders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentFolderList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](SegmentFolderListBuilder::count)
    /// - [`folders`](SegmentFolderListBuilder::folders)
    pub fn build(self) -> Result<SegmentFolderList, BuildError> {
        Ok(SegmentFolderList {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            folders: self
                .folders
                .ok_or_else(|| BuildError::missing_field("folders"))?,
        })
    }
}
