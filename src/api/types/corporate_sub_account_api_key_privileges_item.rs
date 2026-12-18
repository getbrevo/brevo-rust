pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CorporateSubAccountApiKeyPrivilegesItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<CorporateSubAccountApiKeyPrivilegesItemAction>,
}

impl CorporateSubAccountApiKeyPrivilegesItem {
    pub fn builder() -> CorporateSubAccountApiKeyPrivilegesItemBuilder {
        <CorporateSubAccountApiKeyPrivilegesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CorporateSubAccountApiKeyPrivilegesItemBuilder {
    resource: Option<String>,
    action: Option<CorporateSubAccountApiKeyPrivilegesItemAction>,
}

impl CorporateSubAccountApiKeyPrivilegesItemBuilder {
    pub fn resource(mut self, value: impl Into<String>) -> Self {
        self.resource = Some(value.into());
        self
    }

    pub fn action(mut self, value: CorporateSubAccountApiKeyPrivilegesItemAction) -> Self {
        self.action = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CorporateSubAccountApiKeyPrivilegesItem`].
    pub fn build(self) -> Result<CorporateSubAccountApiKeyPrivilegesItem, BuildError> {
        Ok(CorporateSubAccountApiKeyPrivilegesItem {
            resource: self.resource,
            action: self.action,
        })
    }
}
