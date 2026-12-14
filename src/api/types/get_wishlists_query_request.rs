pub use crate::prelude::*;

/// Query parameters for getWishlists
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetWishlistsQueryRequest {
    /// Email address of the contact. At least one of `email_id`, `phone_id` or `ext_id` is required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_id: Option<String>,
    /// Phone number of the contact, with country code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_id: Option<String>,
    /// Contact ID in your system
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext_id: Option<String>,
    /// Return only the wishlists of this store
    #[serde(rename = "storeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_id: Option<String>,
}

impl GetWishlistsQueryRequest {
    pub fn builder() -> GetWishlistsQueryRequestBuilder {
        <GetWishlistsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetWishlistsQueryRequestBuilder {
    email_id: Option<String>,
    phone_id: Option<String>,
    ext_id: Option<String>,
    store_id: Option<String>,
}

impl GetWishlistsQueryRequestBuilder {
    pub fn email_id(mut self, value: impl Into<String>) -> Self {
        self.email_id = Some(value.into());
        self
    }

    pub fn phone_id(mut self, value: impl Into<String>) -> Self {
        self.phone_id = Some(value.into());
        self
    }

    pub fn ext_id(mut self, value: impl Into<String>) -> Self {
        self.ext_id = Some(value.into());
        self
    }

    pub fn store_id(mut self, value: impl Into<String>) -> Self {
        self.store_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetWishlistsQueryRequest`].
    pub fn build(self) -> Result<GetWishlistsQueryRequest, BuildError> {
        Ok(GetWishlistsQueryRequest {
            email_id: self.email_id,
            phone_id: self.phone_id,
            ext_id: self.ext_id,
            store_id: self.store_id,
        })
    }
}
