pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateBrandResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl UpdateBrandResponse {
    pub fn builder() -> UpdateBrandResponseBuilder {
        <UpdateBrandResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateBrandResponseBuilder {
    message: Option<String>,
}

impl UpdateBrandResponseBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateBrandResponse`].
    pub fn build(self) -> Result<UpdateBrandResponse, BuildError> {
        Ok(UpdateBrandResponse {
            message: self.message,
        })
    }
}
