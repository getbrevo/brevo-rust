pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Segment {
    #[serde(default)]
    pub id: i64,
    #[serde(rename = "segmentName")]
    #[serde(default)]
    pub segment_name: String,
    #[serde(rename = "segmentFolderId")]
    #[serde(default)]
    pub segment_folder_id: SegmentFolderId,
    /// Folder name
    #[serde(rename = "categoryName")]
    #[serde(default)]
    pub category_name: String,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub updated_at: DateTime<FixedOffset>,
}

impl Segment {
    pub fn builder() -> SegmentBuilder {
        <SegmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentBuilder {
    id: Option<i64>,
    segment_name: Option<String>,
    segment_folder_id: Option<SegmentFolderId>,
    category_name: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl SegmentBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn segment_name(mut self, value: impl Into<String>) -> Self {
        self.segment_name = Some(value.into());
        self
    }

    pub fn segment_folder_id(mut self, value: SegmentFolderId) -> Self {
        self.segment_folder_id = Some(value);
        self
    }

    pub fn category_name(mut self, value: impl Into<String>) -> Self {
        self.category_name = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Segment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SegmentBuilder::id)
    /// - [`segment_name`](SegmentBuilder::segment_name)
    /// - [`segment_folder_id`](SegmentBuilder::segment_folder_id)
    /// - [`category_name`](SegmentBuilder::category_name)
    /// - [`created_at`](SegmentBuilder::created_at)
    /// - [`updated_at`](SegmentBuilder::updated_at)
    pub fn build(self) -> Result<Segment, BuildError> {
        Ok(Segment {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            segment_name: self
                .segment_name
                .ok_or_else(|| BuildError::missing_field("segment_name"))?,
            segment_folder_id: self
                .segment_folder_id
                .ok_or_else(|| BuildError::missing_field("segment_folder_id"))?,
            category_name: self
                .category_name
                .ok_or_else(|| BuildError::missing_field("category_name"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
