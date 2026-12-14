pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetAssociatedRecordsResponseItemsItem {
    /// The source record this associated record belongs to. Only returned with `identifier_type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<GetAssociatedRecordsResponseItemsItemSource>,
    /// The associated record. `ext_id`, `attributes`, `created_at` and `updated_at` are omitted when they are not available for the record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<GetAssociatedRecordsResponseItemsItemObject>,
    /// Object type of the associated record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

impl GetAssociatedRecordsResponseItemsItem {
    pub fn builder() -> GetAssociatedRecordsResponseItemsItemBuilder {
        <GetAssociatedRecordsResponseItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAssociatedRecordsResponseItemsItemBuilder {
    source: Option<GetAssociatedRecordsResponseItemsItemSource>,
    object: Option<GetAssociatedRecordsResponseItemsItemObject>,
    r#type: Option<String>,
}

impl GetAssociatedRecordsResponseItemsItemBuilder {
    pub fn source(mut self, value: GetAssociatedRecordsResponseItemsItemSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn object(mut self, value: GetAssociatedRecordsResponseItemsItemObject) -> Self {
        self.object = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetAssociatedRecordsResponseItemsItem`].
    pub fn build(self) -> Result<GetAssociatedRecordsResponseItemsItem, BuildError> {
        Ok(GetAssociatedRecordsResponseItemsItem {
            source: self.source,
            object: self.object,
            r#type: self.r#type,
        })
    }
}
