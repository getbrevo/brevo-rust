pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddWishlistItemRequest {
    /// UTC date-time (YYYY-MM-DDTHH:mm:ssZ) when the product was added to the wishlist. Defaults to the time of the request.
    #[serde(rename = "addedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub added_at: Option<DateTime<FixedOffset>>,
    /// Product ID as saved in the shop
    #[serde(rename = "productId")]
    #[serde(default)]
    pub product_id: String,
    /// Wished quantity
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
    /// ID of the wished variant, as saved in the shop. When set, the variant must exist as a product in your Brevo catalog.
    #[serde(rename = "variantId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<String>,
    pub identifiers: WishlistContactIdentifiers,
    /// Name of the wishlist. Used when the wishlist is created by this request, or to rename it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// ID of the store the wishlist belongs to
    #[serde(rename = "storeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_id: Option<String>,
}

impl AddWishlistItemRequest {
    pub fn builder() -> AddWishlistItemRequestBuilder {
        <AddWishlistItemRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddWishlistItemRequestBuilder {
    added_at: Option<DateTime<FixedOffset>>,
    product_id: Option<String>,
    quantity: Option<i64>,
    variant_id: Option<String>,
    identifiers: Option<WishlistContactIdentifiers>,
    name: Option<String>,
    store_id: Option<String>,
}

impl AddWishlistItemRequestBuilder {
    pub fn added_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.added_at = Some(value);
        self
    }

    pub fn product_id(mut self, value: impl Into<String>) -> Self {
        self.product_id = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn variant_id(mut self, value: impl Into<String>) -> Self {
        self.variant_id = Some(value.into());
        self
    }

    pub fn identifiers(mut self, value: WishlistContactIdentifiers) -> Self {
        self.identifiers = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn store_id(mut self, value: impl Into<String>) -> Self {
        self.store_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AddWishlistItemRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`product_id`](AddWishlistItemRequestBuilder::product_id)
    /// - [`identifiers`](AddWishlistItemRequestBuilder::identifiers)
    pub fn build(self) -> Result<AddWishlistItemRequest, BuildError> {
        Ok(AddWishlistItemRequest {
            added_at: self.added_at,
            product_id: self
                .product_id
                .ok_or_else(|| BuildError::missing_field("product_id"))?,
            quantity: self.quantity,
            variant_id: self.variant_id,
            identifiers: self
                .identifiers
                .ok_or_else(|| BuildError::missing_field("identifiers"))?,
            name: self.name,
            store_id: self.store_id,
        })
    }
}
