pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CorporateSubAccountApiKey {
    /// API key value. Masked (ending with the 6-character identifier) everywhere except in the response to the create call, which is the only time the full key is returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Name of the API key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 6-character alphanumeric key identifier, used as `keyId` in the key endpoints
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    /// Status of the API key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Email of the account that created the key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Whether this is an MCP key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_mcp: Option<bool>,
    /// MCP key value, only set for MCP keys
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_key: Option<String>,
    /// Creation timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<DateTime<FixedOffset>>,
    /// Last update timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_date: Option<DateTime<FixedOffset>>,
    /// Last usage timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_used_date: Option<DateTime<FixedOffset>>,
    /// Expiry timestamp, null if the key never expires
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_at: Option<DateTime<FixedOffset>>,
    /// Only set when the key has a privileges document configured
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_mode: Option<CorporateSubAccountApiKeyAccessMode>,
    /// Only set when `access_mode` is `restricted`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privileges: Option<Vec<CorporateSubAccountApiKeyPrivilegesItem>>,
}

impl CorporateSubAccountApiKey {
    pub fn builder() -> CorporateSubAccountApiKeyBuilder {
        <CorporateSubAccountApiKeyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CorporateSubAccountApiKeyBuilder {
    key: Option<String>,
    name: Option<String>,
    identifier: Option<String>,
    status: Option<String>,
    email: Option<String>,
    is_mcp: Option<bool>,
    mcp_key: Option<String>,
    created_date: Option<DateTime<FixedOffset>>,
    updated_date: Option<DateTime<FixedOffset>>,
    last_used_date: Option<DateTime<FixedOffset>>,
    expiry_at: Option<DateTime<FixedOffset>>,
    access_mode: Option<CorporateSubAccountApiKeyAccessMode>,
    privileges: Option<Vec<CorporateSubAccountApiKeyPrivilegesItem>>,
}

impl CorporateSubAccountApiKeyBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn identifier(mut self, value: impl Into<String>) -> Self {
        self.identifier = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn is_mcp(mut self, value: bool) -> Self {
        self.is_mcp = Some(value);
        self
    }

    pub fn mcp_key(mut self, value: impl Into<String>) -> Self {
        self.mcp_key = Some(value.into());
        self
    }

    pub fn created_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_date = Some(value);
        self
    }

    pub fn updated_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_date = Some(value);
        self
    }

    pub fn last_used_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_used_date = Some(value);
        self
    }

    pub fn expiry_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expiry_at = Some(value);
        self
    }

    pub fn access_mode(mut self, value: CorporateSubAccountApiKeyAccessMode) -> Self {
        self.access_mode = Some(value);
        self
    }

    pub fn privileges(mut self, value: Vec<CorporateSubAccountApiKeyPrivilegesItem>) -> Self {
        self.privileges = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CorporateSubAccountApiKey`].
    pub fn build(self) -> Result<CorporateSubAccountApiKey, BuildError> {
        Ok(CorporateSubAccountApiKey {
            key: self.key,
            name: self.name,
            identifier: self.identifier,
            status: self.status,
            email: self.email,
            is_mcp: self.is_mcp,
            mcp_key: self.mcp_key,
            created_date: self.created_date,
            updated_date: self.updated_date,
            last_used_date: self.last_used_date,
            expiry_at: self.expiry_at,
            access_mode: self.access_mode,
            privileges: self.privileges,
        })
    }
}
