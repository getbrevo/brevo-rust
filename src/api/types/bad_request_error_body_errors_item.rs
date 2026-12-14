pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BadRequestErrorBodyErrorsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl BadRequestErrorBodyErrorsItem {
    pub fn builder() -> BadRequestErrorBodyErrorsItemBuilder {
        <BadRequestErrorBodyErrorsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BadRequestErrorBodyErrorsItemBuilder {
    path: Option<String>,
    code: Option<String>,
    message: Option<String>,
}

impl BadRequestErrorBodyErrorsItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BadRequestErrorBodyErrorsItem`].
    pub fn build(self) -> Result<BadRequestErrorBodyErrorsItem, BuildError> {
        Ok(BadRequestErrorBodyErrorsItem {
            path: self.path,
            code: self.code,
            message: self.message,
        })
    }
}
