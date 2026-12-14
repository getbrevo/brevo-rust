pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FetchBrandFromWebsiteRequest {
    /// Website to look up, for example `acme.com`. It is reduced to a host name and must end in a real top-level domain.
    #[serde(default)]
    pub website: String,
}

impl FetchBrandFromWebsiteRequest {
    pub fn builder() -> FetchBrandFromWebsiteRequestBuilder {
        <FetchBrandFromWebsiteRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FetchBrandFromWebsiteRequestBuilder {
    website: Option<String>,
}

impl FetchBrandFromWebsiteRequestBuilder {
    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FetchBrandFromWebsiteRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`website`](FetchBrandFromWebsiteRequestBuilder::website)
    pub fn build(self) -> Result<FetchBrandFromWebsiteRequest, BuildError> {
        Ok(FetchBrandFromWebsiteRequest {
            website: self
                .website
                .ok_or_else(|| BuildError::missing_field("website"))?,
        })
    }
}
