pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ValidateWorkflowResponse {
    /// True when `POST /automation/workflows` would accept this body
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid: Option<bool>,
    /// Every problem found, each with the JSON `path` in the request (for example steps[2].time_delay.duration), a `code` (required, invalid_value, invalid_graph, unknown_field (a key the request does not have; `version` or `confirm_contact_exit` without `workflow_id` means an update body: validate it with `workflow_id`), unknown_step, unsupported_type, restricted_by_plan, not_available, event_not_found, template_not_found; with `workflow_id` also version_required, version_conflict, unsupported_workflow, unknown_step_id, unknown_trigger_id, unsupported_setting and contacts_would_exit) and a `message`. Empty when valid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<ValidateWorkflowResponseErrorsItem>>,
    /// Problems that do not block the draft but should be resolved before activating it, each with `path`, `code` and `message`: template_inactive and template_no_sender (with `template_id`; a template made with `POST /smtp/templates` sends from the sender of its `senderId`, so pass an active sender from `GET /senders` when you make one), reentry_recommended (path triggers[i]) for an order_created, cart_updated, page_visited, contact_match_one_segment or anniversary trigger when `reentry` is not allowed, because each contact will then run the workflow at most once, ever; list_name_replaced and segment_name_replaced (a list or segment name differs from the account's; the account's name is stored); unicode_needed (SMS content with characters outside the GSM 7-bit alphabet and unicode false); us_compliance_off (organisation_prefix or unsubscribe_instructions sent with manage_us_compliance false; they are not stored); event_data_unavailable (a call_webhook include_event_data, or SMS content with `{{ params.* }}` and no event_data, when not every trigger is an event: the event variables stay empty).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<ValidateWorkflowResponseWarningsItem>>,
    /// When valid, the automation as it would be created or, with `workflow_id`, as it would be after the edit. Its `version` is only a preview of the version after the edit; never send it as `version` (send `current_version`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<AutomationWorkflowDefinition>,
    /// With `workflow_id` only. What the edit would do, as `PUT /automation/workflows/{workflowId}` returns it (workflow name_changed, description_changed and reentry_changed; triggers and steps kept, changed, added, replaced, removed, moved, where moved is a subset of kept; templates copied and kept)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changes: Option<HashMap<String, serde_json::Value>>,
    /// With `workflow_id` only. `{"waiting_contacts", "steps": [{id, type, waiting_contacts}]}`: the contacts waiting on steps the edit removes from an active or paused automation; they would leave it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact: Option<HashMap<String, serde_json::Value>>,
    /// With `workflow_id`, always (valid or not). The automation's stored version, the one to send as `version` to `PUT /automation/workflows/{workflowId}`; when it differs from the `version` you sent, the answer has a version_conflict error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_version: Option<String>,
    /// With `workflow_id`, on an unsupported_workflow error only. The parts the public API cannot express, each `{kind (trigger, step, condition or workflow, as for more than 3 entry triggers), id, type, reason}`; the automation can only be edited in the Brevo editor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsupported: Option<Vec<HashMap<String, serde_json::Value>>>,
}

impl ValidateWorkflowResponse {
    pub fn builder() -> ValidateWorkflowResponseBuilder {
        <ValidateWorkflowResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ValidateWorkflowResponseBuilder {
    valid: Option<bool>,
    errors: Option<Vec<ValidateWorkflowResponseErrorsItem>>,
    warnings: Option<Vec<ValidateWorkflowResponseWarningsItem>>,
    definition: Option<AutomationWorkflowDefinition>,
    changes: Option<HashMap<String, serde_json::Value>>,
    impact: Option<HashMap<String, serde_json::Value>>,
    current_version: Option<String>,
    unsupported: Option<Vec<HashMap<String, serde_json::Value>>>,
}

impl ValidateWorkflowResponseBuilder {
    pub fn valid(mut self, value: bool) -> Self {
        self.valid = Some(value);
        self
    }

    pub fn errors(mut self, value: Vec<ValidateWorkflowResponseErrorsItem>) -> Self {
        self.errors = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<ValidateWorkflowResponseWarningsItem>) -> Self {
        self.warnings = Some(value);
        self
    }

    pub fn definition(mut self, value: AutomationWorkflowDefinition) -> Self {
        self.definition = Some(value);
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

    pub fn current_version(mut self, value: impl Into<String>) -> Self {
        self.current_version = Some(value.into());
        self
    }

    pub fn unsupported(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.unsupported = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ValidateWorkflowResponse`].
    pub fn build(self) -> Result<ValidateWorkflowResponse, BuildError> {
        Ok(ValidateWorkflowResponse {
            valid: self.valid,
            errors: self.errors,
            warnings: self.warnings,
            definition: self.definition,
            changes: self.changes,
            impact: self.impact,
            current_version: self.current_version,
            unsupported: self.unsupported,
        })
    }
}
