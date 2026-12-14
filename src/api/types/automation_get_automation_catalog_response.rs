pub use crate::prelude::*;

/// The trigger types and step types this account can use, each with its name and a short description.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAutomationCatalogResponse {
    /// Trigger types this account can use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub triggers: Option<Vec<GetAutomationCatalogResponseTriggersItem>>,
    /// Triggers this account cannot use yet, with what they need. Always present (empty when none).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unavailable_triggers: Option<Vec<GetAutomationCatalogResponseUnavailableTriggersItem>>,
    /// Step types this account can use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<GetAutomationCatalogResponseStepsItem>>,
}

impl GetAutomationCatalogResponse {
    pub fn builder() -> GetAutomationCatalogResponseBuilder {
        <GetAutomationCatalogResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAutomationCatalogResponseBuilder {
    triggers: Option<Vec<GetAutomationCatalogResponseTriggersItem>>,
    unavailable_triggers: Option<Vec<GetAutomationCatalogResponseUnavailableTriggersItem>>,
    steps: Option<Vec<GetAutomationCatalogResponseStepsItem>>,
}

impl GetAutomationCatalogResponseBuilder {
    pub fn triggers(mut self, value: Vec<GetAutomationCatalogResponseTriggersItem>) -> Self {
        self.triggers = Some(value);
        self
    }

    pub fn unavailable_triggers(
        mut self,
        value: Vec<GetAutomationCatalogResponseUnavailableTriggersItem>,
    ) -> Self {
        self.unavailable_triggers = Some(value);
        self
    }

    pub fn steps(mut self, value: Vec<GetAutomationCatalogResponseStepsItem>) -> Self {
        self.steps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAutomationCatalogResponse`].
    pub fn build(self) -> Result<GetAutomationCatalogResponse, BuildError> {
        Ok(GetAutomationCatalogResponse {
            triggers: self.triggers,
            unavailable_triggers: self.unavailable_triggers,
            steps: self.steps,
        })
    }
}
