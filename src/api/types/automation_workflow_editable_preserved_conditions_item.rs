pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowEditablePreservedConditionsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<AutomationWorkflowEditablePreservedConditionsItemKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// The condition's stored event name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

impl AutomationWorkflowEditablePreservedConditionsItem {
    pub fn builder() -> AutomationWorkflowEditablePreservedConditionsItemBuilder {
        <AutomationWorkflowEditablePreservedConditionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowEditablePreservedConditionsItemBuilder {
    kind: Option<AutomationWorkflowEditablePreservedConditionsItemKind>,
    id: Option<i64>,
    r#type: Option<String>,
}

impl AutomationWorkflowEditablePreservedConditionsItemBuilder {
    pub fn kind(mut self, value: AutomationWorkflowEditablePreservedConditionsItemKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowEditablePreservedConditionsItem`].
    pub fn build(self) -> Result<AutomationWorkflowEditablePreservedConditionsItem, BuildError> {
        Ok(AutomationWorkflowEditablePreservedConditionsItem {
            kind: self.kind,
            id: self.id,
            r#type: self.r#type,
        })
    }
}
