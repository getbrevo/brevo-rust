pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetWishlistsResponseWishlistsItem {
    /// Wishlist ID as saved in the shop
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<WishlistItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "storeId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_id: Option<String>,
    #[serde(rename = "updatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub updated_at: Option<DateTime<FixedOffset>>,
}

impl GetWishlistsResponseWishlistsItem {
    pub fn builder() -> GetWishlistsResponseWishlistsItemBuilder {
        <GetWishlistsResponseWishlistsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetWishlistsResponseWishlistsItemBuilder {
    id: Option<String>,
    items: Option<Vec<WishlistItem>>,
    name: Option<String>,
    store_id: Option<String>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl GetWishlistsResponseWishlistsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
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

    /// Consumes the builder and constructs a [`GetWishlistsResponseWishlistsItem`].
    pub fn build(self) -> Result<GetWishlistsResponseWishlistsItem, BuildError> {
        Ok(GetWishlistsResponseWishlistsItem {
            id: self.id,
            items: self.items,
            name: self.name,
            store_id: self.store_id,
            updated_at: self.updated_at,
        })
    }
}
