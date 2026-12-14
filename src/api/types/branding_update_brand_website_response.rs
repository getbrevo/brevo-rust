pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateBrandWebsiteResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl UpdateBrandWebsiteResponse {
    pub fn builder() -> UpdateBrandWebsiteResponseBuilder {
        <UpdateBrandWebsiteResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateBrandWebsiteResponseBuilder {
    message: Option<String>,
}

impl UpdateBrandWebsiteResponseBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateBrandWebsiteResponse`].
    pub fn build(self) -> Result<UpdateBrandWebsiteResponse, BuildError> {
        Ok(UpdateBrandWebsiteResponse {
            message: self.message,
        })
    }
}
