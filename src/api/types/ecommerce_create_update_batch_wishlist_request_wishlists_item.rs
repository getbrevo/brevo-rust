pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateUpdateBatchWishlistRequestWishlistsItem {
    /// Wishlist ID as saved in the shop
    #[serde(default)]
    pub id: String,
    /// Set to `true` when importing past data, so that no `wishlist_item_added` or `wishlist_item_removed` event is generated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub historical: Option<bool>,
    pub identifiers: WishlistContactIdentifiers,
    /// Complete list of the products in the wishlist (maximum 500). A product and variant pair can appear only once. Products that do not exist in your Brevo catalog are ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<WishlistItem>>,
    /// Name of the wishlist
    #[serde(default)]
    pub name: String,
    /// ID of the store the wishlist belongs to
    #[serde(rename = "storeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_id: Option<String>,
    /// UTC date-time (YYYY-MM-DDTHH:mm:ssZ) of the last change of the wishlist in the shop. Defaults to the time of the request. A request older than the stored wishlist is ignored.
    #[serde(rename = "updatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub updated_at: Option<DateTime<FixedOffset>>,
}

impl CreateUpdateBatchWishlistRequestWishlistsItem {
    pub fn builder() -> CreateUpdateBatchWishlistRequestWishlistsItemBuilder {
        <CreateUpdateBatchWishlistRequestWishlistsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateUpdateBatchWishlistRequestWishlistsItemBuilder {
    id: Option<String>,
    historical: Option<bool>,
    identifiers: Option<WishlistContactIdentifiers>,
    items: Option<Vec<WishlistItem>>,
    name: Option<String>,
    store_id: Option<String>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl CreateUpdateBatchWishlistRequestWishlistsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn historical(mut self, value: bool) -> Self {
        self.historical = Some(value);
        self
    }

    pub fn identifiers(mut self, value: WishlistContactIdentifiers) -> Self {
        self.identifiers = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<WishlistItem>) -> Self {
        self.items = Some(value);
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

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateUpdateBatchWishlistRequestWishlistsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateUpdateBatchWishlistRequestWishlistsItemBuilder::id)
    /// - [`identifiers`](CreateUpdateBatchWishlistRequestWishlistsItemBuilder::identifiers)
    /// - [`name`](CreateUpdateBatchWishlistRequestWishlistsItemBuilder::name)
    pub fn build(self) -> Result<CreateUpdateBatchWishlistRequestWishlistsItem, BuildError> {
        Ok(CreateUpdateBatchWishlistRequestWishlistsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            historical: self.historical,
            identifiers: self
                .identifiers
                .ok_or_else(|| BuildError::missing_field("identifiers"))?,
            items: self.items,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            store_id: self.store_id,
            updated_at: self.updated_at,
        })
    }
}
