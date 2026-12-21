pub use crate::prelude::*;

/// Returned by GET by id. The definition is translated from the stored segment on every request (never stored separately), in canonical form. All or nothing: if any condition can't be expressed in v1, `definition` is omitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SegmentDetail {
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
    #[serde(rename = "contactCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_count: Option<i64>,
    #[serde(rename = "countStatus")]
    pub count_status: CountStatus,
    #[serde(rename = "countUpdatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count_updated_at: Option<DateTime<FixedOffset>>,
    /// Omitted when the segment can't be expressed in v1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<SegmentDefinition>,
}

impl SegmentDetail {
    pub fn builder() -> SegmentDetailBuilder {
        <SegmentDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDetailBuilder {
    id: Option<i64>,
    segment_name: Option<String>,
    segment_folder_id: Option<SegmentFolderId>,
    category_name: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
    contact_count: Option<i64>,
    count_status: Option<CountStatus>,
    count_updated_at: Option<DateTime<FixedOffset>>,
    definition: Option<SegmentDefinition>,
}

impl SegmentDetailBuilder {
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

    pub fn contact_count(mut self, value: i64) -> Self {
        self.contact_count = Some(value);
        self
    }

    pub fn count_status(mut self, value: CountStatus) -> Self {
        self.count_status = Some(value);
        self
    }

    pub fn count_updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.count_updated_at = Some(value);
        self
    }

    pub fn definition(mut self, value: SegmentDefinition) -> Self {
        self.definition = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SegmentDetailBuilder::id)
    /// - [`segment_name`](SegmentDetailBuilder::segment_name)
    /// - [`segment_folder_id`](SegmentDetailBuilder::segment_folder_id)
    /// - [`category_name`](SegmentDetailBuilder::category_name)
    /// - [`created_at`](SegmentDetailBuilder::created_at)
    /// - [`updated_at`](SegmentDetailBuilder::updated_at)
    /// - [`count_status`](SegmentDetailBuilder::count_status)
    pub fn build(self) -> Result<SegmentDetail, BuildError> {
        Ok(SegmentDetail {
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
            contact_count: self.contact_count,
            count_status: self
                .count_status
                .ok_or_else(|| BuildError::missing_field("count_status"))?,
            count_updated_at: self.count_updated_at,
            definition: self.definition,
        })
    }
}
