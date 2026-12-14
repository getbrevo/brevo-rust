pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateWorkflowResponseWarningsItem {
    /// Where the problem is, for example steps[1].send_email.template_id or triggers[0]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// template_inactive, template_no_sender, reentry_recommended, event_data_unavailable, list_name_replaced, segment_name_replaced, unicode_needed or us_compliance_off
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// What the warning means and how to resolve it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The template concerned (template warnings only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<i64>,
}

impl CreateWorkflowResponseWarningsItem {
    pub fn builder() -> CreateWorkflowResponseWarningsItemBuilder {
        <CreateWorkflowResponseWarningsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWorkflowResponseWarningsItemBuilder {
    path: Option<String>,
    code: Option<String>,
    message: Option<String>,
    template_id: Option<i64>,
}

impl CreateWorkflowResponseWarningsItemBuilder {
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

    /// Consumes the builder and constructs a [`CreateWorkflowResponseWarningsItem`].
    pub fn build(self) -> Result<CreateWorkflowResponseWarningsItem, BuildError> {
        Ok(CreateWorkflowResponseWarningsItem {
            path: self.path,
            code: self.code,
            message: self.message,
            template_id: self.template_id,
        })
    }
}
