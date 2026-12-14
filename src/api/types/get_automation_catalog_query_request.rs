pub use crate::prelude::*;

/// Query parameters for getAutomationCatalog
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAutomationCatalogQueryRequest {
    /// Optional. Return only the trigger and step types of one category, the editor's sidebar categories in lower case. `crm` is accepted for `deals`. The value is case-sensitive; any other value is refused with 400.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<GetAutomationCatalogRequestCategory>,
}

impl GetAutomationCatalogQueryRequest {
    pub fn builder() -> GetAutomationCatalogQueryRequestBuilder {
        <GetAutomationCatalogQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAutomationCatalogQueryRequestBuilder {
    category: Option<GetAutomationCatalogRequestCategory>,
}

impl GetAutomationCatalogQueryRequestBuilder {
    pub fn category(mut self, value: GetAutomationCatalogRequestCategory) -> Self {
        self.category = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAutomationCatalogQueryRequest`].
    pub fn build(self) -> Result<GetAutomationCatalogQueryRequest, BuildError> {
        Ok(GetAutomationCatalogQueryRequest {
            category: self.category,
        })
    }
}
