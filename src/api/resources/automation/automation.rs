use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct AutomationClient {
    pub http_client: HttpClient,
}

impl AutomationClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns the trigger types and step types your account can use in an automation workflow, each with a short description.
    ///
    /// Only the types listed are accepted by `POST /automation/workflows`: a type that is missing is not available for your account (plan or setup). The API supports these triggers: `added_to_lists`, `removed_from_lists`, `order_created`, `cart_updated`, `custom_event`, `contact_match_one_segment`, `anniversary`, `page_visited` and `manual_trigger`; and these steps: `send_email`, `time_delay`, `add_to_list`, `remove_from_list`, `update_contact_attribute`, `call_webhook`, `send_sms`, `delete_contact`, `blocklist_contact`, `start_another_workflow`, `go_to_step` and `percentage_split`. Steps run one after the other; a `percentage_split` divides contacts between paths and a `go_to_step` jumps back to an earlier step. Conditions and other splits (if/else, wait until an event) can only be set in the Brevo automation editor.
    ///
    /// A step can list `unavailable_fields`: fields not enabled for your account, refused when sent (for example `auth` and `headers` of `call_webhook` when webhook authentication is not enabled). `order_created` and `cart_updated` need eCommerce enabled for the account: until it is, they are returned in `unavailable_triggers` with a `message` saying what to set up in Brevo.
    ///
    /// Use `category` to list one category only, for example `contacts`, `ecommerce` or `messaging`. Each returned type also has its `category`.
    ///
    /// # Arguments
    ///
    /// * `category` - Optional. Return only the trigger and step types of one category, the editor's sidebar categories in lower case. `crm` is accepted for `deals`. The value is case-sensitive; any other value is refused with 400.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .automation
    ///         .get_automation_catalog(
    ///             &GetAutomationCatalogQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_automation_catalog(
        &self,
        request: &GetAutomationCatalogQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetAutomationCatalogResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "automation/catalog",
                None,
                QueryBuilder::new()
                    .serialize("category", request.category.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the JSON Schema of one trigger type or step type listed by `GET /automation/catalog`: its fields, which ones are required and their allowed values.
    ///
    /// For a trigger, the fields go next to `type` in the trigger object. For a step, they go in an object named after the step type, for example `{"id": "mail", "type": "send_email", "send_email": {"template_id": 12}, "next": null}`.
    ///
    /// A field with `x-lookup` takes an ID from another resource. The value names that lookup: `lists_get_lists` is `GET /contacts/lists`, `segments_get_segments` is `GET /contacts/segments`, `attributes_get_attributes` is `GET /contacts/attributes`, `templates_get_smtp_templates` is `GET /smtp/templates`, `transac_templates_get_sms_templates` is `GET /transactionalSMS/templates`, `senders_get_senders` is `GET /senders` and `automation_list_workflows` is `GET /automation/workflows`.
    ///
    /// # Arguments
    ///
    /// * `type_` - A trigger type or step type, exactly as listed by `GET /automation/catalog` (for example `send_email`, `start_another_workflow`, `go_to_step`, `percentage_split`). A type the catalog does not list is answered with 404.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .automation
    ///         .get_automation_step_schema(&"type".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_automation_step_schema(
        &self,
        type_: &str,
        options: Option<RequestOptions>,
    ) -> Result<GetAutomationStepSchemaResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("automation/catalog/{}/schema", type_),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns the account's automation workflows with their ID, name and status, newest first. Filter by part of the name with `name` and by status with `status`. At most `limit` workflows are returned (50 by default); when `total_workflows_count` is larger, page with `offset`.
    ///
    /// # Arguments
    ///
    /// * `name` - Optional. Part of the automation's name, case-insensitive (for example "welcome" finds "Welcome series"). A value made only of digits also matches the automation with that ID. 1 to 255 characters.
    /// * `status` - Optional. Only automations with this status. active, pause, or inactive (a draft or a stopped automation).
    /// * `limit` - Optional. Number of automations to return, 1 to 100 (default 50). If `total_workflows_count` is larger than the number returned, page with `offset` or narrow with `name`.
    /// * `offset` - Optional. Number of matching automations to skip, for paging with `limit`.
    /// * `trigger_types` - Optional. Comma-separated object types that start the automation, as the Brevo automation list filters them (`contacts` for automations on contacts). Usually leave it out.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .automation
    ///         .list_workflows(
    ///             &ListWorkflowsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_workflows(
        &self,
        request: &ListWorkflowsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListWorkflowsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "automation/workflows",
                None,
                QueryBuilder::new()
                    .string("name", request.name.clone())
                    .serialize("status", request.status.clone())
                    .int("limit", request.limit.clone())
                    .int("offset", request.offset.clone())
                    .string("triggerTypes", request.trigger_types.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Creates a whole automation workflow (triggers and steps) as a draft, in one call. The workflow is never activated by this call: activate it with `PUT /automation/workflows/{workflowId}/status`.
    ///
    /// Get the available types from `GET /automation/catalog` and the fields of each type from `GET /automation/catalog/{type}/schema`. IDs of lists, segments, attributes, templates and senders come from `GET /contacts/lists`, `GET /contacts/segments`, `GET /contacts/attributes`, `GET /smtp/templates` and `GET /senders`. To check a body without creating anything, send it to `POST /automation/workflows/validate`.
    ///
    /// When the body is not valid, nothing is created and the 400 lists every problem with its JSON path. Each `send_email` template is copied for the workflow. The response has the new workflow's ID, the same `warnings` as validation (for example `list_name_replaced`, `reentry_recommended` or `event_data_unavailable`), and its `definition` as `GET /automation/workflows/{workflowId}` returns it.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .automation
    ///         .create_workflow(
    ///             &CreateWorkflowRequest {
    ///                 name: "Welcome series".to_string(),
    ///                 triggers: vec![CreateWorkflowRequestTriggersItem {
    ///                     r#type: CreateWorkflowRequestTriggersItemType::AddedToLists,
    ///                     lists: None,
    ///                     event_name: None,
    ///                     segment: None,
    ///                     schedule: None,
    ///                     attribute: None,
    ///                     when: None,
    ///                     offset: None,
    ///                 }],
    ///                 steps: vec![CreateWorkflowRequestStepsItem {
    ///                     id: "mail".to_string(),
    ///                     r#type: CreateWorkflowRequestStepsItemType::SendEmail,
    ///                     next: None,
    ///                     send_email: None,
    ///                     time_delay: None,
    ///                     add_to_list: None,
    ///                     remove_from_list: None,
    ///                     update_contact_attribute: None,
    ///                     call_webhook: None,
    ///                     send_sms: None,
    ///                     delete_contact: None,
    ///                     blocklist_contact: None,
    ///                     start_another_workflow: None,
    ///                     go_to_step: None,
    ///                     percentage_split: None,
    ///                 }],
    ///                 description: None,
    ///                 reentry: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_workflow(
        &self,
        request: &CreateWorkflowRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateWorkflowResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "automation/workflows",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Checks a whole automation workflow, the same body as `POST /automation/workflows`, against your account, without creating or changing anything. A 200 does not mean the workflow is valid: read `valid`. Unknown fields and values of the wrong JSON type are reported there too, as `unknown_field` and `invalid_value` errors.
    ///
    /// The response lists every problem with its JSON path and a `code`: a wrong or missing field, an unknown template, list, segment, attribute or custom event (`template_not_found`, `list_not_found`, `segment_not_found`, `attribute_not_found`, `event_not_found`), a type your plan does not include (`restricted_by_plan`), a field not enabled for your account (`not_available`), steps that do not form valid paths (`invalid_graph`), or a `start_another_workflow` target that does not exist (`workflow_not_found`, `workflow_step_not_found`). It also lists warnings that do not block, each with a `message`, for example `reentry_recommended` (a recurring trigger without `reentry` allowed runs each contact through the workflow at most once), `destination_inactive` (a `start_another_workflow` target that is not active), `loop_without_delay` (a `go_to_step` loop with no `time_delay`), `list_name_replaced`, `segment_name_replaced`, `unicode_needed`, `us_compliance_off` and `event_data_unavailable`.
    ///
    /// With `workflow_id`, the body is checked as an edit of that workflow, exactly as `PUT /automation/workflows/{workflowId}` would apply it: send `version` and the integer IDs of the triggers and steps the edit keeps. A label written as a whole number, such as "3", is not a label: it is the id 3, so it names the existing trigger or step 3 (refused with `unknown_trigger_id` or `unknown_step_id` when there is none). Give new triggers and steps labels that contain a letter. The response then adds `changes`, `impact` (contacts waiting on steps the edit removes) and `current_version`, and a refusal of the edit (`version_conflict`, `unsupported_workflow`, `contacts_would_exit`) is returned as an error of a `valid: false` response. Without `workflow_id`, `version` and `confirm_contact_exit` are refused.
    ///
    /// # Arguments
    ///
    /// * `workflow_id` - Optional. The ID of an existing automation. The body is then checked as an edit of it, exactly as `PUT /automation/workflows/{workflowId}` would apply it (send `version` and the integer ids of the nodes it keeps), and the answer adds `changes` and `impact`. Nothing is written.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .automation
    ///         .validate_workflow(
    ///             &ValidateWorkflowRequest {
    ///                 name: "Welcome series".to_string(),
    ///                 triggers: vec![ValidateWorkflowRequestTriggersItem {
    ///                     id: None,
    ///                     r#type: ValidateWorkflowRequestTriggersItemType::AddedToLists,
    ///                     lists: None,
    ///                     event_name: None,
    ///                     segment: None,
    ///                     schedule: None,
    ///                     attribute: None,
    ///                     when: None,
    ///                     offset: None,
    ///                 }],
    ///                 steps: vec![ValidateWorkflowRequestStepsItem {
    ///                     id: ValidateWorkflowRequestStepsItemId::Integer(1),
    ///                     r#type: ValidateWorkflowRequestStepsItemType::SendEmail,
    ///                     next: Default::default(),
    ///                     send_email: None,
    ///                     time_delay: None,
    ///                     add_to_list: None,
    ///                     remove_from_list: None,
    ///                     update_contact_attribute: None,
    ///                     call_webhook: None,
    ///                     send_sms: None,
    ///                     delete_contact: None,
    ///                     blocklist_contact: None,
    ///                     start_another_workflow: None,
    ///                     go_to_step: None,
    ///                     percentage_split: None,
    ///                 }],
    ///                 workflow_id: None,
    ///                 description: None,
    ///                 reentry: None,
    ///                 version: None,
    ///                 confirm_contact_exit: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn validate_workflow(
        &self,
        request: &ValidateWorkflowRequest,
        options: Option<RequestOptions>,
    ) -> Result<ValidateWorkflowResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "automation/workflows/validate",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .int("workflow_id", request.workflow_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns how an automation workflow is built: its name, status, `editor_url` (the link that opens it in the Brevo automation editor), re-entry, and its triggers and steps in order, with their settings under the same names as `POST /automation/workflows` takes. It also returns `version`, which `PUT /automation/workflows/{workflowId}` needs.
    ///
    /// Step IDs are the ones Brevo assigned, not the labels sent at creation. Secrets are never returned: webhook `auth` and `headers` are left out, and a webhook `url` reads back as its origin only (`https://host`), because its path and query can hold a secret. Settings that are not stored are left out, and a trigger with `incomplete: true` (a custom event with no event picked, or a list trigger with no list) starts nothing. A `go_to_step` reads back with `next: null` and `go_to_step.step`; a `start_another_workflow` with the target's `workflow_name` and `step_name`; a `percentage_split` as `split.variants` and as `percentage_split`. Each email step's `message` has the `template_name` and `subject` of the email it sends.
    ///
    /// To edit a workflow, call this with `format=request`: `request` is the body to edit and send to `PUT /automation/workflows/{workflowId}`, with the integer IDs of the existing triggers and steps.
    ///
    /// The read view also returns steps set in the Brevo editor that the API cannot create, such as conditions and WhatsApp messages; their `type` is listed in the schema.
    ///
    /// # Arguments
    ///
    /// * `workflow_id` - ID of the automation workflow
    /// * `format` - `request` returns the workflow as an editable body for `PUT /automation/workflows/{workflowId}` (`version`, `request`, `templates`, `unsupported`, `preserved`) instead of the read view.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .automation
    ///         .get_workflow(
    ///             1000000,
    ///             &GetWorkflowQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_workflow(
        &self,
        workflow_id: i64,
        request: &GetWorkflowQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetWorkflowResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("automation/workflows/{}", workflow_id),
                None,
                QueryBuilder::new()
                    .string("format", request.format.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Replaces the definition of an existing automation workflow (a draft, an active or a paused one): its name, description, re-entry, triggers and steps. A `description` or `reentry` left out is removed. The status does not change: use `PUT /automation/workflows/{workflowId}/status` for that.
    ///
    /// Start from `GET /automation/workflows/{workflowId}?format=request`: its `request` is this body, with the `version` to send. The integer `id` of an existing trigger or step keeps it, and contacts waiting on a kept step stay on it; a text label, such as `reminder`, adds a new one; a stored trigger or step the body leaves out is removed. A label written as a whole number, such as "3", is not a label: it is the id 3, so it names the existing trigger or step 3 (refused with `unknown_trigger_id` or `unknown_step_id` when there is none). Give new triggers and steps labels that contain a letter. IDs are never reused, and a step whose type changes is replaced by a new step. A `send_email` step sent with the `template_id` it already uses keeps its copy of the template. A `call_webhook` step keeps its stored URL, auth and headers only when its `url` is sent back exactly as read (the origin); changing the URL of a webhook that has stored auth or headers without sending them again is refused with `unsupported_setting`.
    ///
    /// To see what an edit would do without writing it, send the same body to `POST /automation/workflows/validate?workflow_id={workflowId}`.
    ///
    /// Refusals, with nothing changed: 409 `version_conflict` (the workflow changed since it was read: read it again and redo the edit), 409 `unsupported_workflow` (it has conditions or other parts the API cannot express, listed in `unsupported`: edit it in the Brevo automation editor), 409 `contacts_would_exit` (contacts wait on steps the edit removes from an active or paused workflow: send `confirm_contact_exit: true` to accept), and 400 with every problem and its path (`unknown_step_id`: an integer ID that is not a step of this workflow).
    ///
    /// # Arguments
    ///
    /// * `workflow_id` - ID of the automation workflow to edit
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .automation
    ///         .update_workflow(
    ///             1000000,
    ///             &UpdateWorkflowRequest {
    ///                 name: "Welcome series".to_string(),
    ///                 triggers: vec![UpdateWorkflowRequestTriggersItem {
    ///                     id: None,
    ///                     r#type: UpdateWorkflowRequestTriggersItemType::AddedToLists,
    ///                     lists: None,
    ///                     event_name: None,
    ///                     segment: None,
    ///                     schedule: None,
    ///                     attribute: None,
    ///                     when: None,
    ///                     offset: None,
    ///                 }],
    ///                 steps: vec![UpdateWorkflowRequestStepsItem {
    ///                     id: UpdateWorkflowRequestStepsItemId::Integer(1),
    ///                     r#type: UpdateWorkflowRequestStepsItemType::SendEmail,
    ///                     next: Default::default(),
    ///                     send_email: None,
    ///                     time_delay: None,
    ///                     add_to_list: None,
    ///                     remove_from_list: None,
    ///                     update_contact_attribute: None,
    ///                     call_webhook: None,
    ///                     send_sms: None,
    ///                     delete_contact: None,
    ///                     blocklist_contact: None,
    ///                     start_another_workflow: None,
    ///                     go_to_step: None,
    ///                     percentage_split: None,
    ///                 }],
    ///                 version: "v1.b8ae68c34cca6767f93e7a371b35a9ec".to_string(),
    ///                 description: None,
    ///                 reentry: None,
    ///                 confirm_contact_exit: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_workflow(
        &self,
        workflow_id: i64,
        request: &UpdateWorkflowRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateWorkflowResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("automation/workflows/{}", workflow_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the performance of one automation workflow over a date range: how many contacts started, finished or were suspended, how many are in it now, its conversions, and its message metrics per channel (email, SMS, WhatsApp, push). With `include=steps`, it also returns the contact count of every step and the message metrics of each message step.
    ///
    /// Give either `date_range`, or `from_date` and `to_date` together, or neither for all the data since the workflow was created. A metric that a channel does not report is `null`, never 0. Rates are fractions between 0 and 1, rounded to 4 decimals, and `null` when their denominator is 0.
    ///
    /// # Arguments
    ///
    /// * `workflow_id` - ID of the automation workflow
    /// * `date_range` - A preset date range ending now. Cannot be combined with `from_date` or `to_date`.
    /// * `from_date` - Start of a custom date range, `YYYY-MM-DD` or `YYYY-MM-DDThh:mm:ssZ`. Required with `to_date`, and before it.
    /// * `to_date` - End of a custom date range, `YYYY-MM-DD` or `YYYY-MM-DDThh:mm:ssZ`. Required with `from_date`.
    /// * `include` - `steps` adds the `steps` array to the response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .automation
    ///         .get_workflow_metrics(
    ///             1000000,
    ///             &GetWorkflowMetricsQueryRequest {
    ///                 from_date: Some("2026-11-01".to_string()),
    ///                 to_date: Some("2026-11-30".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_workflow_metrics(
        &self,
        workflow_id: i64,
        request: &GetWorkflowMetricsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AutomationWorkflowMetrics, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("automation/workflows/{}/metrics", workflow_id),
                None,
                QueryBuilder::new()
                    .serialize("date_range", request.date_range.clone())
                    .string("from_date", request.from_date.clone())
                    .string("to_date", request.to_date.clone())
                    .string("include", request.include.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Activates (`active`), pauses (`pause`) or stops (`inactive`) an automation workflow.
    ///
    /// - `active` starts it for real contacts. Before activating, resolve the warnings returned when the workflow was created (for example an email template with no sender).
    /// - `pause` stops new contacts from entering. The contacts already in the workflow continue through it.
    /// - `inactive` stops the workflow, and every contact still in it leaves it. This cannot be undone for those contacts.
    ///
    /// A status change is applied asynchronously: while the previous one is still running, the request is refused with 409 `status_change_in_progress`; wait the `Retry-After` seconds and read the workflow to see its status.
    ///
    /// Some refusals currently come back as `{"error": "<text>"}`, without `code` and `message`: see the 400 and 500 responses.
    ///
    /// # Arguments
    ///
    /// * `workflow_id` - ID of the automation workflow
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .automation
    ///         .update_workflow_status(
    ///             1000000,
    ///             &UpdateWorkflowStatusRequest {
    ///                 status: UpdateWorkflowStatusRequestStatus::Active,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_workflow_status(
        &self,
        workflow_id: i64,
        request: &UpdateWorkflowStatusRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateWorkflowStatusResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("automation/workflows/{}/status", workflow_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
