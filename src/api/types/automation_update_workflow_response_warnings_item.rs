pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateWorkflowResponseWarningsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<i64>,
}

impl UpdateWorkflowResponseWarningsItem {
    pub fn builder() -> UpdateWorkflowResponseWarningsItemBuilder {
        <UpdateWorkflowResponseWarningsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWorkflowResponseWarningsItemBuilder {
    path: Option<String>,
    code: Option<String>,
    message: Option<String>,
    template_id: Option<i64>,
}

impl UpdateWorkflowResponseWarningsItemBuilder {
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

    pub fn template_id(mut self, value: i64) -> Self {
        self.template_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateWorkflowResponseWarningsItem`].
    pub fn build(self) -> Result<UpdateWorkflowResponseWarningsItem, BuildError> {
        Ok(UpdateWorkflowResponseWarningsItem {
            path: self.path,
            code: self.code,
            message: self.message,
            template_id: self.template_id,
        })
    }
}
