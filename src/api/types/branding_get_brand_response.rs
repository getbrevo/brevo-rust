pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetBrandResponse {
    /// Website of the brand kit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// The brand kit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branding: Option<GetBrandResponseBranding>,
}

impl GetBrandResponse {
    pub fn builder() -> GetBrandResponseBuilder {
        <GetBrandResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetBrandResponseBuilder {
    website: Option<String>,
    branding: Option<GetBrandResponseBranding>,
}

impl GetBrandResponseBuilder {
    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }

    pub fn branding(mut self, value: GetBrandResponseBranding) -> Self {
        self.branding = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetBrandResponse`].
    pub fn build(self) -> Result<GetBrandResponse, BuildError> {
        Ok(GetBrandResponse {
            website: self.website,
            branding: self.branding,
        })
    }
}
