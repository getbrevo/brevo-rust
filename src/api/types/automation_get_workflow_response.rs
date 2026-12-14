pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum GetWorkflowResponse {
    AutomationWorkflowDefinition(AutomationWorkflowDefinition),

    AutomationWorkflowEditable(AutomationWorkflowEditable),
}

impl GetWorkflowResponse {
    pub fn is_automation_workflow_definition(&self) -> bool {
        matches!(self, Self::AutomationWorkflowDefinition(_))
    }

    pub fn is_automation_workflow_editable(&self) -> bool {
        matches!(self, Self::AutomationWorkflowEditable(_))
    }

    pub fn as_automation_workflow_definition(&self) -> Option<&AutomationWorkflowDefinition> {
        match self {
            Self::AutomationWorkflowDefinition(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_automation_workflow_definition(self) -> Option<AutomationWorkflowDefinition> {
        match self {
            Self::AutomationWorkflowDefinition(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_automation_workflow_editable(&self) -> Option<&AutomationWorkflowEditable> {
        match self {
            Self::AutomationWorkflowEditable(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_automation_workflow_editable(self) -> Option<AutomationWorkflowEditable> {
        match self {
            Self::AutomationWorkflowEditable(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for GetWorkflowResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AutomationWorkflowDefinition(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::AutomationWorkflowEditable(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
