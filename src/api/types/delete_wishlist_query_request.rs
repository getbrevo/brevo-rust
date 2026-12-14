pub use crate::prelude::*;

/// Query parameters for deleteWishlist
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteWishlistQueryRequest {
    /// ID of the store the wishlist belongs to
    #[serde(rename = "storeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_id: Option<String>,
}

impl DeleteWishlistQueryRequest {
    pub fn builder() -> DeleteWishlistQueryRequestBuilder {
        <DeleteWishlistQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteWishlistQueryRequestBuilder {
    store_id: Option<String>,
}

impl DeleteWishlistQueryRequestBuilder {
    pub fn store_id(mut self, value: impl Into<String>) -> Self {
        self.store_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteWishlistQueryRequest`].
    pub fn build(self) -> Result<DeleteWishlistQueryRequest, BuildError> {
        Ok(DeleteWishlistQueryRequest {
            store_id: self.store_id,
        })
    }
}
