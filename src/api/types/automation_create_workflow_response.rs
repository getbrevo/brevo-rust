pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateWorkflowResponse {
    /// ID of the new automation. The draft is listed in Brevo under Automations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// Status of the new automation. Always a draft (inactive) until it is activated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Problems that do not block the draft but should be resolved before activating it, the same as validate returns, for example an email template that is inactive or has no sender, a recurring trigger without re-entry, or a list name replaced by the account's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<CreateWorkflowResponseWarningsItem>>,
    /// The new workflow, as `GET /automation/workflows/{workflowId}` returns it, with `editor_url`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<AutomationWorkflowDefinition>,
}

impl CreateWorkflowResponse {
    pub fn builder() -> CreateWorkflowResponseBuilder {
        <CreateWorkflowResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWorkflowResponseBuilder {
    id: Option<i64>,
    status: Option<String>,
    warnings: Option<Vec<CreateWorkflowResponseWarningsItem>>,
    definition: Option<AutomationWorkflowDefinition>,
}

impl CreateWorkflowResponseBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn warnings(mut self, value: Vec<CreateWorkflowResponseWarningsItem>) -> Self {
        self.warnings = Some(value);
        self
    }

    pub fn definition(mut self, value: AutomationWorkflowDefinition) -> Self {
        self.definition = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateWorkflowResponse`].
    pub fn build(self) -> Result<CreateWorkflowResponse, BuildError> {
        Ok(CreateWorkflowResponse {
            id: self.id,
            status: self.status,
            warnings: self.warnings,
            definition: self.definition,
        })
    }
}
