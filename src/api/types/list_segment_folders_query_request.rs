pub use crate::prelude::*;

/// Query parameters for listSegmentFolders
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListSegmentFoldersQueryRequest {
    /// Number of folders per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Index of the first folder of the page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<SortOrder>,
}

impl ListSegmentFoldersQueryRequest {
    pub fn builder() -> ListSegmentFoldersQueryRequestBuilder {
        <ListSegmentFoldersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSegmentFoldersQueryRequestBuilder {
    limit: Option<i64>,
    offset: Option<i64>,
    sort: Option<SortOrder>,
}

impl ListSegmentFoldersQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    pub fn sort(mut self, value: SortOrder) -> Self {
        self.sort = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSegmentFoldersQueryRequest`].
    pub fn build(self) -> Result<ListSegmentFoldersQueryRequest, BuildError> {
        Ok(ListSegmentFoldersQueryRequest {
            limit: self.limit,
            offset: self.offset,
            sort: self.sort,
        })
    }
}
