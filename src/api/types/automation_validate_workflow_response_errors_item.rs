pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ValidateWorkflowResponseErrorsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl ValidateWorkflowResponseErrorsItem {
    pub fn builder() -> ValidateWorkflowResponseErrorsItemBuilder {
        <ValidateWorkflowResponseErrorsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ValidateWorkflowResponseErrorsItemBuilder {
    path: Option<String>,
    code: Option<String>,
    message: Option<String>,
}

impl ValidateWorkflowResponseErrorsItemBuilder {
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

    /// Consumes the builder and constructs a [`ValidateWorkflowResponseErrorsItem`].
    pub fn build(self) -> Result<ValidateWorkflowResponseErrorsItem, BuildError> {
        Ok(ValidateWorkflowResponseErrorsItem {
            path: self.path,
            code: self.code,
            message: self.message,
        })
    }
}
