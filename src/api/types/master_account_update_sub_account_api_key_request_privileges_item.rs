pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateSubAccountApiKeyRequestPrivilegesItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<UpdateSubAccountApiKeyRequestPrivilegesItemAction>,
}

impl UpdateSubAccountApiKeyRequestPrivilegesItem {
    pub fn builder() -> UpdateSubAccountApiKeyRequestPrivilegesItemBuilder {
        <UpdateSubAccountApiKeyRequestPrivilegesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSubAccountApiKeyRequestPrivilegesItemBuilder {
    resource: Option<String>,
    action: Option<UpdateSubAccountApiKeyRequestPrivilegesItemAction>,
}

impl UpdateSubAccountApiKeyRequestPrivilegesItemBuilder {
    pub fn resource(mut self, value: impl Into<String>) -> Self {
        self.resource = Some(value.into());
        self
    }

    pub fn action(mut self, value: UpdateSubAccountApiKeyRequestPrivilegesItemAction) -> Self {
        self.action = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSubAccountApiKeyRequestPrivilegesItem`].
    pub fn build(self) -> Result<UpdateSubAccountApiKeyRequestPrivilegesItem, BuildError> {
        Ok(UpdateSubAccountApiKeyRequestPrivilegesItem {
            resource: self.resource,
            action: self.action,
        })
    }
}
