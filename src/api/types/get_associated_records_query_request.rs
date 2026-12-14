pub use crate::prelude::*;

/// Query parameters for getAssociatedRecords
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAssociatedRecordsQueryRequest {
    /// Internal Brevo ID of the source record. Must be a positive integer. Provide exactly one of `id`, `ext_id`, `email` or `sms`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// External ID of the source record in your system. Provide exactly one of `id`, `ext_id`, `email` or `sms`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext_id: Option<String>,
    /// Email address of the source contact. Only accepted when `object_type` is `contact`. Provide exactly one of `id`, `ext_id`, `email` or `sms`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Phone number of the source contact, including the country code. It may be given with or without a leading `+`; percent-encode the `+` as `%2B`, because a literal `+` in a query string is read as a space. Only accepted when `object_type` is `contact`. Provide exactly one of `id`, `ext_id`, `email` or `sms`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms: Option<String>,
    /// How the values of `identifier` identify the source records. Use with `identifier`, instead of `id`, `ext_id`, `email` or `sms`. For a custom object type: `object_id` or `ext_id`. For `contact`: `contact_id`, `ext_id`, `email_id`, `phone_id`, `whatsapp_id` or `landline_number_id` (`object_id` is accepted as an alias of `contact_id`). Any other value for the `object_type` returns `400`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier_type: Option<GetAssociatedRecordsRequestIdentifierType>,
    /// Source records to look up, as values of `identifier_type`. Repeat the parameter once per source record, for example `?identifier=crm-4471&identifier=crm-4472`. 1 to 50 values; more returns `400`. Required with `identifier_type`. Percent-encode each value, for example a `+` as `%2B`.
    #[serde(default)]
    pub identifier: Vec<Option<String>>,
    /// Restricts the response to the given associated object types. Repeat the parameter to request several types, for example `?type=contact&type=garage`. Maximum 5 types per call. Associations of every type are returned when omitted.
    #[serde(default)]
    pub r#type: Vec<Option<String>>,
    /// Number of records per page, from 1 to 100. Defaults to 20. Only used with `identifier_type`; ignored with `id`, `ext_id`, `email` or `sms`, which always return 20 records per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Number of records to skip before the first record of the page. Defaults to 0. Increase by the page size (20, or `limit` with `identifier_type`) to fetch the next page. With `identifier_type`, at most 10000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

impl GetAssociatedRecordsQueryRequest {
    pub fn builder() -> GetAssociatedRecordsQueryRequestBuilder {
        <GetAssociatedRecordsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAssociatedRecordsQueryRequestBuilder {
    id: Option<i64>,
    ext_id: Option<String>,
    email: Option<String>,
    sms: Option<String>,
    identifier_type: Option<GetAssociatedRecordsRequestIdentifierType>,
    identifier: Option<Vec<Option<String>>>,
    r#type: Option<Vec<Option<String>>>,
    limit: Option<i64>,
    offset: Option<i64>,
}

impl GetAssociatedRecordsQueryRequestBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn ext_id(mut self, value: impl Into<String>) -> Self {
        self.ext_id = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn sms(mut self, value: impl Into<String>) -> Self {
        self.sms = Some(value.into());
        self
    }

    pub fn identifier_type(mut self, value: GetAssociatedRecordsRequestIdentifierType) -> Self {
        self.identifier_type = Some(value);
        self
    }

    pub fn identifier(mut self, value: Vec<Option<String>>) -> Self {
        self.identifier = Some(value);
        self
    }

    pub fn r#type(mut self, value: Vec<Option<String>>) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAssociatedRecordsQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`identifier`](GetAssociatedRecordsQueryRequestBuilder::identifier)
    /// - [`r#type`](GetAssociatedRecordsQueryRequestBuilder::r#type)
    pub fn build(self) -> Result<GetAssociatedRecordsQueryRequest, BuildError> {
        Ok(GetAssociatedRecordsQueryRequest {
            id: self.id,
            ext_id: self.ext_id,
            email: self.email,
            sms: self.sms,
            identifier_type: self.identifier_type,
            identifier: self
                .identifier
                .ok_or_else(|| BuildError::missing_field("identifier"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            limit: self.limit,
            offset: self.offset,
        })
    }
}
