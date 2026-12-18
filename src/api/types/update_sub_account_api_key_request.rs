pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateSubAccountApiKeyRequest {
    /// New name of the key, unique on the sub-account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New expiry timestamp, between 7 and 365 days from now
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub expiry_at: Option<DateTime<FixedOffset>>,
    /// Access mode of the key. Required for `privileges` to be applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_mode: Option<UpdateSubAccountApiKeyRequestAccessMode>,
    /// Privileges of the key, applied only when `access_mode` is sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privileges: Option<Vec<UpdateSubAccountApiKeyRequestPrivilegesItem>>,
    /// New status of the key. A `readonly` status is a suspension set by Brevo and cannot be set through this endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<UpdateSubAccountApiKeyRequestStatus>,
}

impl UpdateSubAccountApiKeyRequest {
    pub fn builder() -> UpdateSubAccountApiKeyRequestBuilder {
        <UpdateSubAccountApiKeyRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubAccountApiKeyRequestBuilder {
    name: Option<String>,
    expiry_at: Option<DateTime<FixedOffset>>,
    access_mode: Option<UpdateSubAccountApiKeyRequestAccessMode>,
    privileges: Option<Vec<UpdateSubAccountApiKeyRequestPrivilegesItem>>,
    status: Option<UpdateSubAccountApiKeyRequestStatus>,
}

impl UpdateSubAccountApiKeyRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn expiry_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expiry_at = Some(value);
        self
    }

    pub fn access_mode(mut self, value: UpdateSubAccountApiKeyRequestAccessMode) -> Self {
        self.access_mode = Some(value);
        self
    }

    pub fn privileges(mut self, value: Vec<UpdateSubAccountApiKeyRequestPrivilegesItem>) -> Self {
        self.privileges = Some(value);
        self
    }

    pub fn status(mut self, value: UpdateSubAccountApiKeyRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubAccountApiKeyRequest`].
    pub fn build(self) -> Result<UpdateSubAccountApiKeyRequest, BuildError> {
        Ok(UpdateSubAccountApiKeyRequest {
            name: self.name,
            expiry_at: self.expiry_at,
            access_mode: self.access_mode,
            privileges: self.privileges,
            status: self.status,
        })
    }
}
