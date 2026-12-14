pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateBrandWebsiteRequest {
    /// Website the brand kit belongs to, for example `acme.com` or `https://www.acme.com`. It is reduced to a host name and must end in a real top-level domain. An empty string clears the website.
    #[serde(default)]
    pub website: String,
}

impl UpdateBrandWebsiteRequest {
    pub fn builder() -> UpdateBrandWebsiteRequestBuilder {
        <UpdateBrandWebsiteRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateBrandWebsiteRequestBuilder {
    website: Option<String>,
}

impl UpdateBrandWebsiteRequestBuilder {
    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateBrandWebsiteRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`website`](UpdateBrandWebsiteRequestBuilder::website)
    pub fn build(self) -> Result<UpdateBrandWebsiteRequest, BuildError> {
        Ok(UpdateBrandWebsiteRequest {
            website: self
                .website
                .ok_or_else(|| BuildError::missing_field("website"))?,
        })
    }
}
