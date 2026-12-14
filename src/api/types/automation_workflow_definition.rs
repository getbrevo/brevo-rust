pub use crate::prelude::*;

/// An automation workflow as `GET /automation/workflows/{workflowId}` returns it
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AutomationWorkflowDefinition {
    /// ID of the automation
    #[serde(default)]
    pub id: i64,
    /// Name of the automation
    #[serde(default)]
    pub name: String,
    /// Internal description of the automation, when it has one
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Identifies the current content of the automation; `PUT /automation/workflows/{workflowId}` needs it
    #[serde(default)]
    pub version: String,
    /// active, pause, or inactive (a draft or a stopped automation)
    pub status: AutomationWorkflowDefinitionStatus,
    /// Editor the automation was built with
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor: Option<String>,
    /// Link that opens the automation in the Brevo automation editor; left out when not available
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_url: Option<String>,
    /// Entry triggers, each with `id`, `type`, `source` and `reentry` `{"allowed", "delay"}`, plus the trigger's settings with the same names as in `POST /automation/workflows`, when they are stored: `lists` [`{"id", "name"}`], `segment` `{"id", "name"}`, `schedule` `{"time", "timezone", "interval", "day_of_week", ...}`, `attribute`, `when` and `offset` `{"duration", "unit"}` for anniversary, `event_name` for a custom event. A custom event trigger has type `custom_event`, whatever editor made it. A setting that is not stored is left out.
    #[serde(default)]
    pub triggers: Vec<AutomationWorkflowDefinitionTriggersItem>,
    /// Steps in path order, each with `id`, `type` and `next` (the following step id, or null). A delay reads back as `wait` `{"mode", "duration"}`; an email, SMS, WhatsApp or push message as `message` `{"channel", "template_id"}`, and an email `message` also has `template_name` and `subject`, the name and subject of the template the step sends (its copy; left out when the template is missing), and `source_template_id` when known. Conditions and splits carry their branches, and their own `next` is null. A `percentage_split` reads back both as `split.variants` and as a `percentage_split` object, in the shape create and update take. The settings of a step are in the object named after its type, with the same names as in `POST /automation/workflows`, when they are stored: `add_to_list` and `remove_from_list` `{"lists"}`, `update_contact_attribute` `{"attribute", "action", "type", "value", "index", "date_mode", "operation"}`, `call_webhook` `{"url", "include_contact_attributes", "include_event_data"}`, `send_sms` `{"sender", "content" or "template_id", "sms_type", "send_window", "event_data", ...}`, `send_email` `{"tags", "frequency_cap", "send_window", "cc", "bcc", "event_data"}` next to its `message`, `blocklist_contact` `{"scope", "senders"}`, `delete_contact` `{}`, `start_another_workflow` `{"workflow_id", "step_id", "workflow_name", "step_name"}` and `go_to_step` `{"step"}`. Webhook auth and headers are never returned, and a webhook `url` reads back as its origin only (`https://host`): its path and query can hold a secret. A setting that is not stored is left out.
    #[serde(default)]
    pub steps: Vec<AutomationWorkflowDefinitionStepsItem>,
}

impl AutomationWorkflowDefinition {
    pub fn builder() -> AutomationWorkflowDefinitionBuilder {
        <AutomationWorkflowDefinitionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowDefinitionBuilder {
    id: Option<i64>,
    name: Option<String>,
    description: Option<String>,
    version: Option<String>,
    status: Option<AutomationWorkflowDefinitionStatus>,
    editor: Option<String>,
    editor_url: Option<String>,
    triggers: Option<Vec<AutomationWorkflowDefinitionTriggersItem>>,
    steps: Option<Vec<AutomationWorkflowDefinitionStepsItem>>,
}

impl AutomationWorkflowDefinitionBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn status(mut self, value: AutomationWorkflowDefinitionStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn editor(mut self, value: impl Into<String>) -> Self {
        self.editor = Some(value.into());
        self
    }

    pub fn editor_url(mut self, value: impl Into<String>) -> Self {
        self.editor_url = Some(value.into());
        self
    }

    pub fn triggers(mut self, value: Vec<AutomationWorkflowDefinitionTriggersItem>) -> Self {
        self.triggers = Some(value);
        self
    }

    pub fn steps(mut self, value: Vec<AutomationWorkflowDefinitionStepsItem>) -> Self {
        self.steps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowDefinition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AutomationWorkflowDefinitionBuilder::id)
    /// - [`name`](AutomationWorkflowDefinitionBuilder::name)
    /// - [`version`](AutomationWorkflowDefinitionBuilder::version)
    /// - [`status`](AutomationWorkflowDefinitionBuilder::status)
    /// - [`triggers`](AutomationWorkflowDefinitionBuilder::triggers)
    /// - [`steps`](AutomationWorkflowDefinitionBuilder::steps)
    pub fn build(self) -> Result<AutomationWorkflowDefinition, BuildError> {
        Ok(AutomationWorkflowDefinition {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            description: self.description,
            version: self
                .version
                .ok_or_else(|| BuildError::missing_field("version"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            editor: self.editor,
            editor_url: self.editor_url,
            triggers: self
                .triggers
                .ok_or_else(|| BuildError::missing_field("triggers"))?,
            steps: self
                .steps
                .ok_or_else(|| BuildError::missing_field("steps"))?,
        })
    }
}
