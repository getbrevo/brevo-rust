pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutomationWorkflowDefinitionStepsItem {
    /// Step id assigned by Brevo
    #[serde(default)]
    pub id: i64,
    /// Step type. Besides the types `POST /automation/workflows` accepts, the read view returns the types set in the Brevo editor: wait_until_event, conditional_split, smart_split, send_whatsapp, send_push, notify_by_email, send_one_to_one_email, assign_user, update_company_attribute, create_task, create_deal, duplicate_deal, update_deal_attribute, and `other` for any other type. More types may be added.
    #[serde(default)]
    pub r#type: String,
    /// Id of the step that runs after this one; null at the end of a path, and for a step that branches
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<i64>,
    /// Additional properties that are not part of the defined schema.
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

impl AutomationWorkflowDefinitionStepsItem {
    pub fn builder() -> AutomationWorkflowDefinitionStepsItemBuilder {
        <AutomationWorkflowDefinitionStepsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowDefinitionStepsItemBuilder {
    id: Option<i64>,
    r#type: Option<String>,
    next: Option<i64>,
}

impl AutomationWorkflowDefinitionStepsItemBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn next(mut self, value: i64) -> Self {
        self.next = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowDefinitionStepsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AutomationWorkflowDefinitionStepsItemBuilder::id)
    /// - [`r#type`](AutomationWorkflowDefinitionStepsItemBuilder::r#type)
    pub fn build(self) -> Result<AutomationWorkflowDefinitionStepsItem, BuildError> {
        Ok(AutomationWorkflowDefinitionStepsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            next: self.next,
            extra: Default::default(),
        })
    }
}
