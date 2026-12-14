pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateWorkflowResponse {
    /// ID of the automation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// Status of the automation, unchanged by the edit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The new version, the one `GET /automation/workflows/{workflowId}` now returns; send it with the next edit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Problems that do not block, each with `path`, `code`, `message` and, for template warnings, `template_id`. The codes of validation with `workflow_id`, plus: `template_already_copied` (a step kept its copy of a template, so later edits of the source are not used); `contacts_may_exit` (steps of an active or paused workflow were removed, returned even when no contact was waiting on them); `restricted_by_plan`, `not_available`, `event_not_found`, `list_not_found`, `segment_not_found`, `attribute_not_found`, `workflow_not_found` and `workflow_step_not_found` on a trigger or step the edit kept unchanged (create would refuse them); and `propagation_incomplete` (the change is saved but may take up to an hour to reach running contacts; sending the same edit again repairs it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<UpdateWorkflowResponseWarningsItem>>,
    /// What the edit did: `workflow` `{"name_changed", "description_changed", "reentry_changed"}`; `triggers` and `steps` each `{"kept", "changed", "added" [{ref, id, type}], "replaced" [{old_id, old_type, id, type}], "removed", "moved"}` (`moved` is a subset of `kept`: kept nodes now at another place in the chain); and `templates` `{"copied" [{step_id, source_template_id, template_id}], "kept" [{step_id, template_id}]}`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changes: Option<HashMap<String, serde_json::Value>>,
    /// `{"waiting_contacts", "steps": [{id, type, waiting_contacts}]}`: the contacts that were waiting on removed steps of an active or paused automation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact: Option<HashMap<String, serde_json::Value>>,
    /// The workflow after the edit, as `GET /automation/workflows/{workflowId}` returns it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<AutomationWorkflowDefinition>,
}

impl UpdateWorkflowResponse {
    pub fn builder() -> UpdateWorkflowResponseBuilder {
        <UpdateWorkflowResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWorkflowResponseBuilder {
    id: Option<i64>,
    status: Option<String>,
    version: Option<String>,
    warnings: Option<Vec<UpdateWorkflowResponseWarningsItem>>,
    changes: Option<HashMap<String, serde_json::Value>>,
    impact: Option<HashMap<String, serde_json::Value>>,
    definition: Option<AutomationWorkflowDefinition>,
}

impl UpdateWorkflowResponseBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn warnings(mut self, value: Vec<UpdateWorkflowResponseWarningsItem>) -> Self {
        self.warnings = Some(value);
        self
    }

    pub fn changes(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.changes = Some(value);
        self
    }

    pub fn impact(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.impact = Some(value);
        self
    }

    pub fn definition(mut self, value: AutomationWorkflowDefinition) -> Self {
        self.definition = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateWorkflowResponse`].
    pub fn build(self) -> Result<UpdateWorkflowResponse, BuildError> {
        Ok(UpdateWorkflowResponse {
            id: self.id,
            status: self.status,
            version: self.version,
            warnings: self.warnings,
            changes: self.changes,
            impact: self.impact,
            definition: self.definition,
        })
    }
}
