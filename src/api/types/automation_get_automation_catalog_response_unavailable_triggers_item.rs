pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAutomationCatalogResponseUnavailableTriggersItem {
    /// The trigger type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Category of the type, as accepted by the `category` parameter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// What is missing, for example ecommerce_activation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires: Option<String>,
    /// What must be set up in Brevo before the trigger can be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl GetAutomationCatalogResponseUnavailableTriggersItem {
    pub fn builder() -> GetAutomationCatalogResponseUnavailableTriggersItemBuilder {
        <GetAutomationCatalogResponseUnavailableTriggersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAutomationCatalogResponseUnavailableTriggersItemBuilder {
    r#type: Option<String>,
    category: Option<String>,
    requires: Option<String>,
    message: Option<String>,
}

impl GetAutomationCatalogResponseUnavailableTriggersItemBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn requires(mut self, value: impl Into<String>) -> Self {
        self.requires = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetAutomationCatalogResponseUnavailableTriggersItem`].
    pub fn build(self) -> Result<GetAutomationCatalogResponseUnavailableTriggersItem, BuildError> {
        Ok(GetAutomationCatalogResponseUnavailableTriggersItem {
            r#type: self.r#type,
            category: self.category,
            requires: self.requires,
            message: self.message,
        })
    }
}
