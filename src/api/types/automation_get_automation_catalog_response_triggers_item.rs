pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAutomationCatalogResponseTriggersItem {
    /// The trigger type, as used in `triggers[].type`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Category of the type, as accepted by the `category` parameter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// custom_event only. The custom events the account already receives; `event_name` must be one of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_names: Option<Vec<String>>,
    /// no_event_yet for order_created or cart_updated when eCommerce is active but the account has not received such an event yet; the automation starts with the first one. Absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub readiness: Option<String>,
}

impl GetAutomationCatalogResponseTriggersItem {
    pub fn builder() -> GetAutomationCatalogResponseTriggersItemBuilder {
        <GetAutomationCatalogResponseTriggersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAutomationCatalogResponseTriggersItemBuilder {
    r#type: Option<String>,
    category: Option<String>,
    description: Option<String>,
    event_names: Option<Vec<String>>,
    readiness: Option<String>,
}

impl GetAutomationCatalogResponseTriggersItemBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn event_names(mut self, value: Vec<String>) -> Self {
        self.event_names = Some(value);
        self
    }

    pub fn readiness(mut self, value: impl Into<String>) -> Self {
        self.readiness = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetAutomationCatalogResponseTriggersItem`].
    pub fn build(self) -> Result<GetAutomationCatalogResponseTriggersItem, BuildError> {
        Ok(GetAutomationCatalogResponseTriggersItem {
            r#type: self.r#type,
            category: self.category,
            description: self.description,
            event_names: self.event_names,
            readiness: self.readiness,
        })
    }
}
