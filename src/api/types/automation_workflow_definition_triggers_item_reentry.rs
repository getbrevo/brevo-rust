pub use crate::prelude::*;

/// Whether a contact can enter the automation again. The same for every trigger of the workflow.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowDefinitionTriggersItemReentry {
    /// False: each contact runs the workflow at most once, ever
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed: Option<bool>,
    /// Minimum time before a contact can enter again, ISO 8601; left out when none
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<String>,
}

impl AutomationWorkflowDefinitionTriggersItemReentry {
    pub fn builder() -> AutomationWorkflowDefinitionTriggersItemReentryBuilder {
        <AutomationWorkflowDefinitionTriggersItemReentryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowDefinitionTriggersItemReentryBuilder {
    allowed: Option<bool>,
    delay: Option<String>,
}

impl AutomationWorkflowDefinitionTriggersItemReentryBuilder {
    pub fn allowed(mut self, value: bool) -> Self {
        self.allowed = Some(value);
        self
    }

    pub fn delay(mut self, value: impl Into<String>) -> Self {
        self.delay = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowDefinitionTriggersItemReentry`].
    pub fn build(self) -> Result<AutomationWorkflowDefinitionTriggersItemReentry, BuildError> {
        Ok(AutomationWorkflowDefinitionTriggersItemReentry {
            allowed: self.allowed,
            delay: self.delay,
        })
    }
}
