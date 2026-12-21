pub use crate::prelude::*;

/// Query parameters for deleteProductAlert
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteProductAlertQueryRequest {
    /// Contact ID in your system
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext_id: Option<String>,
    /// Email address of the contact
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Sms of the contact
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms: Option<String>,
}

impl DeleteProductAlertQueryRequest {
    pub fn builder() -> DeleteProductAlertQueryRequestBuilder {
        <DeleteProductAlertQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteProductAlertQueryRequestBuilder {
    ext_id: Option<String>,
    email: Option<String>,
    sms: Option<String>,
}

impl DeleteProductAlertQueryRequestBuilder {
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

    /// Consumes the builder and constructs a [`DeleteProductAlertQueryRequest`].
    pub fn build(self) -> Result<DeleteProductAlertQueryRequest, BuildError> {
        Ok(DeleteProductAlertQueryRequest {
            ext_id: self.ext_id,
            email: self.email,
            sms: self.sms,
        })
    }
}
