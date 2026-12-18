pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSubAccountApiKeyRequest {
    /// Name of the API key, unique on the sub-account
    #[serde(default)]
    pub name: String,
    /// Optional expiry timestamp. Omit it, or send null, for a key that never expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_at: Option<DateTime<FixedOffset>>,
    /// Access mode of the key. Required for `privileges` to be applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_mode: Option<CreateSubAccountApiKeyRequestAccessMode>,
    /// Privileges to grant when `access_mode` is `restricted`, where the list must not be empty. Ignored when `access_mode` is `full`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privileges: Option<Vec<CreateSubAccountApiKeyRequestPrivilegesItem>>,
}

impl CreateSubAccountApiKeyRequest {
    pub fn builder() -> CreateSubAccountApiKeyRequestBuilder {
        <CreateSubAccountApiKeyRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSubAccountApiKeyRequestBuilder {
    name: Option<String>,
    expiry_at: Option<DateTime<FixedOffset>>,
    access_mode: Option<CreateSubAccountApiKeyRequestAccessMode>,
    privileges: Option<Vec<CreateSubAccountApiKeyRequestPrivilegesItem>>,
}

impl CreateSubAccountApiKeyRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn expiry_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expiry_at = Some(value);
        self
    }

    pub fn access_mode(mut self, value: CreateSubAccountApiKeyRequestAccessMode) -> Self {
        self.access_mode = Some(value);
        self
    }

    pub fn privileges(mut self, value: Vec<CreateSubAccountApiKeyRequestPrivilegesItem>) -> Self {
        self.privileges = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSubAccountApiKeyRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateSubAccountApiKeyRequestBuilder::name)
    pub fn build(self) -> Result<CreateSubAccountApiKeyRequest, BuildError> {
        Ok(CreateSubAccountApiKeyRequest {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            expiry_at: self.expiry_at,
            access_mode: self.access_mode,
            privileges: self.privileges,
        })
    }
}
