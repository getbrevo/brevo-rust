pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BadRequestErrorBodyError {
    #[serde(default)]
    pub error: String,
}

impl BadRequestErrorBodyError {
    pub fn builder() -> BadRequestErrorBodyErrorBuilder {
        <BadRequestErrorBodyErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BadRequestErrorBodyErrorBuilder {
    error: Option<String>,
}

impl BadRequestErrorBodyErrorBuilder {
    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BadRequestErrorBodyError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`error`](BadRequestErrorBodyErrorBuilder::error)
    pub fn build(self) -> Result<BadRequestErrorBodyError, BuildError> {
        Ok(BadRequestErrorBodyError {
            error: self
                .error
                .ok_or_else(|| BuildError::missing_field("error"))?,
        })
    }
}
