pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WishlistItem {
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
}

impl WishlistItem {
    pub fn builder() -> WishlistItemBuilder {
        <WishlistItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WishlistItemBuilder {
    added_at: Option<DateTime<FixedOffset>>,
    product_id: Option<String>,
    quantity: Option<i64>,
    variant_id: Option<String>,
}

impl WishlistItemBuilder {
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

    /// Consumes the builder and constructs a [`WishlistItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`product_id`](WishlistItemBuilder::product_id)
    pub fn build(self) -> Result<WishlistItem, BuildError> {
        Ok(WishlistItem {
            added_at: self.added_at,
            product_id: self
                .product_id
                .ok_or_else(|| BuildError::missing_field("product_id"))?,
            quantity: self.quantity,
            variant_id: self.variant_id,
        })
    }
}
