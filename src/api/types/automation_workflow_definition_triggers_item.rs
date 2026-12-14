pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutomationWorkflowDefinitionTriggersItem {
    /// Trigger id. Send it back as the trigger's `id` in `PUT /automation/workflows/{workflowId}` to keep the trigger.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// Trigger type; `custom_event` for a custom event, whatever editor made it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Where the event comes from, for example custom
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Whether a contact can enter the automation again. The same for every trigger of the workflow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reentry: Option<AutomationWorkflowDefinitionTriggersItemReentry>,
    /// custom_event only. The custom event's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_name: Option<String>,
    /// Lists that start the automation, each `{"id", "name"}`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<Vec<HashMap<String, serde_json::Value>>>,
    /// The segment `{"id", "name"}`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment: Option<HashMap<String, serde_json::Value>>,
    /// When the trigger runs, as written to `POST /automation/workflows` (day_of_week is ISO, 1=Monday ... 7=Sunday)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<HashMap<String, serde_json::Value>>,
    /// anniversary only. The date attribute.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute: Option<String>,
    /// anniversary only. same_day, before_the_date or after_the_date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// anniversary only. `{"duration", "unit"}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<HashMap<String, serde_json::Value>>,
    /// True when the trigger was saved in the editor without its required choice (a custom event with no event, a list trigger with no list). It starts nothing, and the workflow cannot be edited through the API until it is completed in the editor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub incomplete: Option<bool>,
    /// Additional properties that are not part of the defined schema.
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

impl AutomationWorkflowDefinitionTriggersItem {
    pub fn builder() -> AutomationWorkflowDefinitionTriggersItemBuilder {
        <AutomationWorkflowDefinitionTriggersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowDefinitionTriggersItemBuilder {
    id: Option<i64>,
    r#type: Option<String>,
    source: Option<String>,
    reentry: Option<AutomationWorkflowDefinitionTriggersItemReentry>,
    event_name: Option<String>,
    lists: Option<Vec<HashMap<String, serde_json::Value>>>,
    segment: Option<HashMap<String, serde_json::Value>>,
    schedule: Option<HashMap<String, serde_json::Value>>,
    attribute: Option<String>,
    when: Option<String>,
    offset: Option<HashMap<String, serde_json::Value>>,
    incomplete: Option<bool>,
}

impl AutomationWorkflowDefinitionTriggersItemBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn reentry(mut self, value: AutomationWorkflowDefinitionTriggersItemReentry) -> Self {
        self.reentry = Some(value);
        self
    }

    pub fn event_name(mut self, value: impl Into<String>) -> Self {
        self.event_name = Some(value.into());
        self
    }

    pub fn lists(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn segment(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.segment = Some(value);
        self
    }

    pub fn schedule(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.schedule = Some(value);
        self
    }

    pub fn attribute(mut self, value: impl Into<String>) -> Self {
        self.attribute = Some(value.into());
        self
    }

    pub fn when(mut self, value: impl Into<String>) -> Self {
        self.when = Some(value.into());
        self
    }

    pub fn offset(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.offset = Some(value);
        self
    }

    pub fn incomplete(mut self, value: bool) -> Self {
        self.incomplete = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowDefinitionTriggersItem`].
    pub fn build(self) -> Result<AutomationWorkflowDefinitionTriggersItem, BuildError> {
        Ok(AutomationWorkflowDefinitionTriggersItem {
            id: self.id,
            r#type: self.r#type,
            source: self.source,
            reentry: self.reentry,
            event_name: self.event_name,
            lists: self.lists,
            segment: self.segment,
            schedule: self.schedule,
            attribute: self.attribute,
            when: self.when,
            offset: self.offset,
            incomplete: self.incomplete,
            extra: Default::default(),
        })
    }
}
