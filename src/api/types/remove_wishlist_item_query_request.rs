pub use crate::prelude::*;

/// Query parameters for removeWishlistItem
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RemoveWishlistItemQueryRequest {
    /// ID of the variant to remove. Required when the product was added with a `variantId`.
    #[serde(rename = "variantId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
    /// ID of the store the wishlist belongs to
    #[serde(rename = "storeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_id: Option<String>,
}

impl RemoveWishlistItemQueryRequest {
    pub fn builder() -> RemoveWishlistItemQueryRequestBuilder {
        <RemoveWishlistItemQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RemoveWishlistItemQueryRequestBuilder {
    variant_id: Option<String>,
    store_id: Option<String>,
}

impl RemoveWishlistItemQueryRequestBuilder {
    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    pub fn store_id(mut self, value: impl Into<String>) -> Self {
        self.store_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RemoveWishlistItemQueryRequest`].
    pub fn build(self) -> Result<RemoveWishlistItemQueryRequest, BuildError> {
        Ok(RemoveWishlistItemQueryRequest {
            variant_id: self.variant_id,
            store_id: self.store_id,
        })
    }
}
