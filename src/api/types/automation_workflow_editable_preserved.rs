pub use crate::prelude::*;

/// Stored settings that `request` does not show and that an update keeps
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowEditablePreserved {
    /// Exit and reset conditions of the workflow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conditions: Option<Vec<AutomationWorkflowEditablePreservedConditionsItem>>,
    /// For each trigger or step of `request`, the stored settings it does not show
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<Vec<AutomationWorkflowEditablePreservedSettingsItem>>,
}

impl AutomationWorkflowEditablePreserved {
    pub fn builder() -> AutomationWorkflowEditablePreservedBuilder {
        <AutomationWorkflowEditablePreservedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowEditablePreservedBuilder {
    conditions: Option<Vec<AutomationWorkflowEditablePreservedConditionsItem>>,
    settings: Option<Vec<AutomationWorkflowEditablePreservedSettingsItem>>,
}

impl AutomationWorkflowEditablePreservedBuilder {
    pub fn conditions(
        mut self,
        value: Vec<AutomationWorkflowEditablePreservedConditionsItem>,
    ) -> Self {
        self.conditions = Some(value);
        self
    }

    pub fn settings(mut self, value: Vec<AutomationWorkflowEditablePreservedSettingsItem>) -> Self {
        self.settings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowEditablePreserved`].
    pub fn build(self) -> Result<AutomationWorkflowEditablePreserved, BuildError> {
        Ok(AutomationWorkflowEditablePreserved {
            conditions: self.conditions,
            settings: self.settings,
        })
    }
}
