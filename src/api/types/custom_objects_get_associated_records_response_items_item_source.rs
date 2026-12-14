pub use crate::prelude::*;

/// The source record this associated record belongs to. Only returned with `identifier_type`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAssociatedRecordsResponseItemsItemSource {
    /// Internal Brevo ID of the source record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// The value of `identifier` that names the source record, exactly as it was sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
}

impl GetAssociatedRecordsResponseItemsItemSource {
    pub fn builder() -> GetAssociatedRecordsResponseItemsItemSourceBuilder {
        <GetAssociatedRecordsResponseItemsItemSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAssociatedRecordsResponseItemsItemSourceBuilder {
    id: Option<i64>,
    identifier: Option<String>,
}

impl GetAssociatedRecordsResponseItemsItemSourceBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn identifier(mut self, value: impl Into<String>) -> Self {
        self.identifier = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetAssociatedRecordsResponseItemsItemSource`].
    pub fn build(self) -> Result<GetAssociatedRecordsResponseItemsItemSource, BuildError> {
        Ok(GetAssociatedRecordsResponseItemsItemSource {
            id: self.id,
            identifier: self.identifier,
        })
    }
}
