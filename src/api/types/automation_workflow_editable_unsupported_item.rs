pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowEditableUnsupportedItem {
    /// trigger, step, condition or workflow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl AutomationWorkflowEditableUnsupportedItem {
    pub fn builder() -> AutomationWorkflowEditableUnsupportedItemBuilder {
        <AutomationWorkflowEditableUnsupportedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowEditableUnsupportedItemBuilder {
    kind: Option<String>,
    id: Option<i64>,
    r#type: Option<String>,
    reason: Option<String>,
}

impl AutomationWorkflowEditableUnsupportedItemBuilder {
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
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

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowEditableUnsupportedItem`].
    pub fn build(self) -> Result<AutomationWorkflowEditableUnsupportedItem, BuildError> {
        Ok(AutomationWorkflowEditableUnsupportedItem {
            kind: self.kind,
            id: self.id,
            r#type: self.r#type,
            reason: self.reason,
        })
    }
}
