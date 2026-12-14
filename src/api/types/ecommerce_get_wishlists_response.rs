pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetWishlistsResponse {
    /// Number of wishlists of the contact
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wishlists: Option<Vec<GetWishlistsResponseWishlistsItem>>,
}

impl GetWishlistsResponse {
    pub fn builder() -> GetWishlistsResponseBuilder {
        <GetWishlistsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetWishlistsResponseBuilder {
    count: Option<i64>,
    wishlists: Option<Vec<GetWishlistsResponseWishlistsItem>>,
}

impl GetWishlistsResponseBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn wishlists(mut self, value: Vec<GetWishlistsResponseWishlistsItem>) -> Self {
        self.wishlists = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetWishlistsResponse`].
    pub fn build(self) -> Result<GetWishlistsResponse, BuildError> {
        Ok(GetWishlistsResponse {
            count: self.count,
            wishlists: self.wishlists,
        })
    }
}
