pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAssociatedRecordsResponseErrorsItem {
    /// The value of `identifier` as it was sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    /// `not_found`: no record of `object_type` matches the identifier. `invalid_identifier`: the value is not valid for `identifier_type`, for example empty, or not a positive integer for `object_id` or `contact_id`. `duplicate_identifier`: the identifier names the same source record as an earlier identifier, so its associated records are returned only once, under the earlier identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<GetAssociatedRecordsResponseErrorsItemCode>,
    /// Human-readable explanation of the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl GetAssociatedRecordsResponseErrorsItem {
    pub fn builder() -> GetAssociatedRecordsResponseErrorsItemBuilder {
        <GetAssociatedRecordsResponseErrorsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAssociatedRecordsResponseErrorsItemBuilder {
    identifier: Option<String>,
    code: Option<GetAssociatedRecordsResponseErrorsItemCode>,
    message: Option<String>,
}

impl GetAssociatedRecordsResponseErrorsItemBuilder {
    pub fn identifier(mut self, value: impl Into<String>) -> Self {
        self.identifier = Some(value.into());
        self
    }

    pub fn code(mut self, value: GetAssociatedRecordsResponseErrorsItemCode) -> Self {
        self.code = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetAssociatedRecordsResponseErrorsItem`].
    pub fn build(self) -> Result<GetAssociatedRecordsResponseErrorsItem, BuildError> {
        Ok(GetAssociatedRecordsResponseErrorsItem {
            identifier: self.identifier,
            code: self.code,
            message: self.message,
        })
    }
}
