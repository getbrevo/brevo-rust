pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FetchBrandFromWebsiteResponse {
    /// Domain that was looked up
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Suggested brand kit, in the same shape as `GET /branding/brand` returns. Not saved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branding: Option<HashMap<String, serde_json::Value>>,
}

impl FetchBrandFromWebsiteResponse {
    pub fn builder() -> FetchBrandFromWebsiteResponseBuilder {
        <FetchBrandFromWebsiteResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FetchBrandFromWebsiteResponseBuilder {
    domain: Option<String>,
    branding: Option<HashMap<String, serde_json::Value>>,
}

impl FetchBrandFromWebsiteResponseBuilder {
    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn branding(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.branding = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FetchBrandFromWebsiteResponse`].
    pub fn build(self) -> Result<FetchBrandFromWebsiteResponse, BuildError> {
        Ok(FetchBrandFromWebsiteResponse {
            domain: self.domain,
            branding: self.branding,
        })
    }
}
