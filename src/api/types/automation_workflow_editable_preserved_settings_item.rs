pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowEditablePreservedSettingsItem {
    /// Path of the trigger or step in `request`, for example steps[2]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<String>>,
}

impl AutomationWorkflowEditablePreservedSettingsItem {
    pub fn builder() -> AutomationWorkflowEditablePreservedSettingsItemBuilder {
        <AutomationWorkflowEditablePreservedSettingsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowEditablePreservedSettingsItemBuilder {
    path: Option<String>,
    id: Option<i64>,
    fields: Option<Vec<String>>,
}

impl AutomationWorkflowEditablePreservedSettingsItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn fields(mut self, value: Vec<String>) -> Self {
        self.fields = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowEditablePreservedSettingsItem`].
    pub fn build(self) -> Result<AutomationWorkflowEditablePreservedSettingsItem, BuildError> {
        Ok(AutomationWorkflowEditablePreservedSettingsItem {
            path: self.path,
            id: self.id,
            fields: self.fields,
        })
    }
}
