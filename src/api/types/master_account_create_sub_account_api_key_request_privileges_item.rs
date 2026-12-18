pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSubAccountApiKeyRequestPrivilegesItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<CreateSubAccountApiKeyRequestPrivilegesItemAction>,
}

impl CreateSubAccountApiKeyRequestPrivilegesItem {
    pub fn builder() -> CreateSubAccountApiKeyRequestPrivilegesItemBuilder {
        <CreateSubAccountApiKeyRequestPrivilegesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSubAccountApiKeyRequestPrivilegesItemBuilder {
    resource: Option<String>,
    action: Option<CreateSubAccountApiKeyRequestPrivilegesItemAction>,
}

impl CreateSubAccountApiKeyRequestPrivilegesItemBuilder {
    pub fn resource(mut self, value: impl Into<String>) -> Self {
        self.resource = Some(value.into());
        self
    }

    pub fn action(mut self, value: CreateSubAccountApiKeyRequestPrivilegesItemAction) -> Self {
        self.action = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSubAccountApiKeyRequestPrivilegesItem`].
    pub fn build(self) -> Result<CreateSubAccountApiKeyRequestPrivilegesItem, BuildError> {
        Ok(CreateSubAccountApiKeyRequestPrivilegesItem {
            resource: self.resource,
            action: self.action,
        })
    }
}
