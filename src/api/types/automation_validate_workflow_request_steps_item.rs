pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ValidateWorkflowRequestStepsItem {
    /// Your label for this step, unique in the request. 1 to 32 letters, digits, _ or -. Not stored; Brevo assigns the real step IDs. With `workflow_id` (a dry run of an edit), the integer id of an existing step, as `GET /automation/workflows/{workflowId}` returns it, keeps that step; a text label adds a new step. With `workflow_id`, a label written as a whole number, such as "3", is not a label: it is the id 3, which names the existing step 3 of `workflow_id`, or is refused with `unknown_step_id` when the workflow has no step 3.
    pub id: ValidateWorkflowRequestStepsItemId,
    /// Step type, as listed by `GET /automation/catalog`
    pub r#type: ValidateWorkflowRequestStepsItemType,
    /// The id or label of the step that runs after this one, or null for the last step. Always send it. With `workflow_id`, an integer refers to an existing step.
    pub next: ValidateWorkflowRequestStepsItemNext,
    /// send_email steps only: `{"template_id": <ID of an email template>}`, plus optional "tags" (a non-empty array of unique, non-empty strings), "frequency_cap" (true applies the account's email frequency cap), "send_window" (`{"timezone", "days": [{"day", "from", "to"}]}` or `{"timezone", "exact_date_time"}`) and "cc" and "bcc" (`{"contact_attribute": <exact name of a text attribute that holds an email address>}`; a unique case-insensitive match is rewritten to the account's name, names that differ only in case are refused with invalid_value). The template is copied for this automation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_email: Option<HashMap<String, serde_json::Value>>,
    /// time_delay steps only: `{"duration": "P2D"}`. ISO 8601 duration in months, weeks, days, hours and minutes; at least 1 minute, at most 999 minutes, hours or days and 60 months.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_delay: Option<HashMap<String, serde_json::Value>>,
    /// add_to_list steps only: `{"lists": [{"id": <list ID>, "name": "<list name>"}]}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_to_list: Option<HashMap<String, serde_json::Value>>,
    /// remove_from_list steps only: `{"lists": [{"id": <list ID>, "name": "<list name>"}]}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_from_list: Option<HashMap<String, serde_json::Value>>,
    /// update_contact_attribute steps only: `{"attribute", "action": "set" or "clear", "type": "text", "boolean", "category", "date", "number" or "multiple_choice"}`. "attribute" is the exact name from `GET /contacts/attributes`: an exact match wins, a unique case-insensitive match is rewritten to the account's name, and names that differ only in case are refused with invalid_value listing them. An attribute that Brevo maintains itself, such as _LAST_EMAIL_OPEN_DATE, is refused with not_available; Brevo default attributes such as OPT_IN or DOUBLE_OPT-IN, and user attributes starting with "_", are accepted. With set: "value" (a string for text, true or false for boolean; for category both "index", the integer option value from the attribute's enumeration in `GET /contacts/attributes`, which is what is written to the contact, and "value", that option's label, shown in the editor (if they name different options, the contact gets the index's option); for date with "date_mode": "custom" a date YYYY-MM-DD such as 2026-12-25, any other format is refused); "date_mode": "dynamic" writes the date the step runs and takes no value. For number, set needs "operation": "replace", "add" or "subtract" and a JSON number "value" (not negative with add or subtract); "operation" is refused on other types. For multiple_choice, set takes a non-empty array of option labels from the attribute's multiCategoryOptions. clear takes no value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_contact_attribute: Option<HashMap<String, serde_json::Value>>,
    /// call_webhook steps only: `{"url" (public http or https URL, at most 2048 characters, no credentials in it; localhost, private IP and cluster-internal hosts are refused), "include_contact_attributes": bool, "include_event_data": bool (sends the triggering event; when not every trigger is an event (order_created, cart_updated, custom_event, page_visited) it is accepted with an event_data_unavailable warning, and contacts that did not start from an event send no event data), "auth": {"type": "none", "basic" (username, password) or "token" (token)}, "headers": [{"key", "value"}] (at most 20; keys unique, compared ignoring case; no Authorization header with auth basic or token, which sets it)}`. Errors point at the field: auth.type, auth.username, auth.password, auth.token or headers[i].key. auth and headers are refused (not_available) when `GET /automation/catalog` lists them in call_webhook's `unavailable_fields`: webhook authentication is not enabled for this account. They are never returned by `GET /automation/workflows/{workflowId}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_webhook: Option<HashMap<String, serde_json::Value>>,
    /// send_sms steps only: `{"sender", "content", "sms_type": "transactional" or "marketing", "unicode": bool}`, or "template_id" (an SMS template from `GET /transactionalSMS/templates`, copied for the automation) instead of "content". Optional "send_window", as for send_email. Optional US compliance, text SMS only: "manage_us_compliance", "organisation_prefix", "unsubscribe_instructions" (the last two are used only with manage_us_compliance true). Warnings: unicode_needed when content has characters outside the GSM 7-bit alphabet and unicode is not true; us_compliance_off when organisation_prefix or unsubscribe_instructions are sent without manage_us_compliance true (they are not stored); event_data_unavailable when content uses event variables (`{{ params.* }}`) while not every trigger is an event and no event_data is set (they stay empty).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_sms: Option<HashMap<String, serde_json::Value>>,
    /// delete_contact steps only: `{}` (no fields). Deletes the contact and its data from the account, which cannot be undone. It must be the last step (next null).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete_contact: Option<HashMap<String, serde_json::Value>>,
    /// blocklist_contact steps only: `{"scope": "transactional", "marketing" or "both", "senders": [sender email addresses]}`. transactional blocks transactional emails from the senders listed, marketing every marketing email, both both of them. senders is required with transactional, optional with both and refused with marketing; take them from `GET /senders`, as they are not checked against the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocklist_contact: Option<HashMap<String, serde_json::Value>>,
    /// start_another_workflow steps only: `{"workflow_id": <ID of another automation of the account>, "step_id": <optional step ID of that automation>}`. The contact moves into that automation, at its first step or at `step_id`. The target must be active when contacts reach the step, otherwise they skip it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_another_workflow: Option<HashMap<String, serde_json::Value>>,
    /// go_to_step steps only: `{"step": <id or label of another step of this automation>}`. Jumps back to that step; it ends its path, so its own `next` is null. A contact goes through the same go_to_step at most 5 times.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub go_to_step: Option<HashMap<String, serde_json::Value>>,
    /// percentage_split steps only: `{"variants": [{"percentage": <above 0, at most one decimal>, "next": <first step of the path, or null>}]}`. Divides contacts at random between 2 or more paths whose percentages sum to 100; its own `next` is null. 2 variants on any plan, up to 10 on Enterprise and Pro plans.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentage_split: Option<HashMap<String, serde_json::Value>>,
}

impl ValidateWorkflowRequestStepsItem {
    pub fn builder() -> ValidateWorkflowRequestStepsItemBuilder {
        <ValidateWorkflowRequestStepsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ValidateWorkflowRequestStepsItemBuilder {
    id: Option<ValidateWorkflowRequestStepsItemId>,
    r#type: Option<ValidateWorkflowRequestStepsItemType>,
    next: Option<ValidateWorkflowRequestStepsItemNext>,
    send_email: Option<HashMap<String, serde_json::Value>>,
    time_delay: Option<HashMap<String, serde_json::Value>>,
    add_to_list: Option<HashMap<String, serde_json::Value>>,
    remove_from_list: Option<HashMap<String, serde_json::Value>>,
    update_contact_attribute: Option<HashMap<String, serde_json::Value>>,
    call_webhook: Option<HashMap<String, serde_json::Value>>,
    send_sms: Option<HashMap<String, serde_json::Value>>,
    delete_contact: Option<HashMap<String, serde_json::Value>>,
    blocklist_contact: Option<HashMap<String, serde_json::Value>>,
    start_another_workflow: Option<HashMap<String, serde_json::Value>>,
    go_to_step: Option<HashMap<String, serde_json::Value>>,
    percentage_split: Option<HashMap<String, serde_json::Value>>,
}

impl ValidateWorkflowRequestStepsItemBuilder {
    pub fn id(mut self, value: ValidateWorkflowRequestStepsItemId) -> Self {
        self.id = Some(value);
        self
    }

    pub fn r#type(mut self, value: ValidateWorkflowRequestStepsItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn next(mut self, value: ValidateWorkflowRequestStepsItemNext) -> Self {
        self.next = Some(value);
        self
    }

    pub fn send_email(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.send_email = Some(value);
        self
    }

    pub fn time_delay(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.time_delay = Some(value);
        self
    }

    pub fn add_to_list(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.add_to_list = Some(value);
        self
    }

    pub fn remove_from_list(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.remove_from_list = Some(value);
        self
    }

    pub fn update_contact_attribute(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.update_contact_attribute = Some(value);
        self
    }

    pub fn call_webhook(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.call_webhook = Some(value);
        self
    }

    pub fn send_sms(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.send_sms = Some(value);
        self
    }

    pub fn delete_contact(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.delete_contact = Some(value);
        self
    }

    pub fn blocklist_contact(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.blocklist_contact = Some(value);
        self
    }

    pub fn start_another_workflow(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.start_another_workflow = Some(value);
        self
    }

    pub fn go_to_step(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.go_to_step = Some(value);
        self
    }

    pub fn percentage_split(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.percentage_split = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ValidateWorkflowRequestStepsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ValidateWorkflowRequestStepsItemBuilder::id)
    /// - [`r#type`](ValidateWorkflowRequestStepsItemBuilder::r#type)
    /// - [`next`](ValidateWorkflowRequestStepsItemBuilder::next)
    pub fn build(self) -> Result<ValidateWorkflowRequestStepsItem, BuildError> {
        Ok(ValidateWorkflowRequestStepsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            next: self.next.ok_or_else(|| BuildError::missing_field("next"))?,
            send_email: self.send_email,
            time_delay: self.time_delay,
            add_to_list: self.add_to_list,
            remove_from_list: self.remove_from_list,
            update_contact_attribute: self.update_contact_attribute,
            call_webhook: self.call_webhook,
            send_sms: self.send_sms,
            delete_contact: self.delete_contact,
            blocklist_contact: self.blocklist_contact,
            start_another_workflow: self.start_another_workflow,
            go_to_step: self.go_to_step,
            percentage_split: self.percentage_split,
        })
    }
}
