pub use crate::prelude::*;

/// Query parameters for listSegments
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListSegmentsQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<SortOrder>,
    /// One folder id (24 hexadecimal characters). Returns only that folder's segments, and `count` is the filtered total. The default folder also returns segments without a folder or whose folder was deleted, as they are shown in it. An id that matches no folder returns 200 with an empty list; an empty or malformed value returns 400 invalid_parameter.
    #[serde(rename = "segmentFolderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_folder_id: Option<String>,
}

impl ListSegmentsQueryRequest {
    pub fn builder() -> ListSegmentsQueryRequestBuilder {
        <ListSegmentsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSegmentsQueryRequestBuilder {
    limit: Option<i64>,
    offset: Option<i64>,
    sort: Option<SortOrder>,
    segment_folder_id: Option<String>,
}

impl ListSegmentsQueryRequestBuilder {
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

    pub fn segment_folder_id(mut self, value: impl Into<String>) -> Self {
        self.segment_folder_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListSegmentsQueryRequest`].
    pub fn build(self) -> Result<ListSegmentsQueryRequest, BuildError> {
        Ok(ListSegmentsQueryRequest {
            limit: self.limit,
            offset: self.offset,
            sort: self.sort,
            segment_folder_id: self.segment_folder_id,
        })
    }
}
