pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAutomationCatalogResponseStepsItem {
    /// The step type, as used in `steps[].type`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Category of the type, as accepted by the `category` parameter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Fields of this step that are not enabled for this account and are refused with `not_available`, for example ["auth", "headers"] on call_webhook when webhook authentication is not enabled. Absent when every field is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unavailable_fields: Option<Vec<String>>,
}

impl GetAutomationCatalogResponseStepsItem {
    pub fn builder() -> GetAutomationCatalogResponseStepsItemBuilder {
        <GetAutomationCatalogResponseStepsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAutomationCatalogResponseStepsItemBuilder {
    r#type: Option<String>,
    category: Option<String>,
    description: Option<String>,
    unavailable_fields: Option<Vec<String>>,
}

impl GetAutomationCatalogResponseStepsItemBuilder {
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

    pub fn unavailable_fields(mut self, value: Vec<String>) -> Self {
        self.unavailable_fields = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAutomationCatalogResponseStepsItem`].
    pub fn build(self) -> Result<GetAutomationCatalogResponseStepsItem, BuildError> {
        Ok(GetAutomationCatalogResponseStepsItem {
            r#type: self.r#type,
            category: self.category,
            description: self.description,
            unavailable_fields: self.unavailable_fields,
        })
    }
}
