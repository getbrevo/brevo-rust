pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteSubAccountApiKeyResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

impl DeleteSubAccountApiKeyResponse {
    pub fn builder() -> DeleteSubAccountApiKeyResponseBuilder {
        <DeleteSubAccountApiKeyResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteSubAccountApiKeyResponseBuilder {
    status: Option<String>,
}

impl DeleteSubAccountApiKeyResponseBuilder {
    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteSubAccountApiKeyResponse`].
    pub fn build(self) -> Result<DeleteSubAccountApiKeyResponse, BuildError> {
        Ok(DeleteSubAccountApiKeyResponse {
            status: self.status,
        })
    }
}
