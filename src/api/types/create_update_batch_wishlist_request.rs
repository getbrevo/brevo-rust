pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateUpdateBatchWishlistRequest {
    /// Array of wishlists (1 to 100)
    #[serde(default)]
    pub wishlists: Vec<CreateUpdateBatchWishlistRequestWishlistsItem>,
}

impl CreateUpdateBatchWishlistRequest {
    pub fn builder() -> CreateUpdateBatchWishlistRequestBuilder {
        <CreateUpdateBatchWishlistRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateUpdateBatchWishlistRequestBuilder {
    wishlists: Option<Vec<CreateUpdateBatchWishlistRequestWishlistsItem>>,
}

impl CreateUpdateBatchWishlistRequestBuilder {
    pub fn wishlists(mut self, value: Vec<CreateUpdateBatchWishlistRequestWishlistsItem>) -> Self {
        self.wishlists = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateUpdateBatchWishlistRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`wishlists`](CreateUpdateBatchWishlistRequestBuilder::wishlists)
    pub fn build(self) -> Result<CreateUpdateBatchWishlistRequest, BuildError> {
        Ok(CreateUpdateBatchWishlistRequest {
            wishlists: self
                .wishlists
                .ok_or_else(|| BuildError::missing_field("wishlists"))?,
        })
    }
}
