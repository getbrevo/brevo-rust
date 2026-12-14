pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateCustomRoleRequestPrivilegesItem {
    #[serde(default)]
    pub feature: String,
    #[serde(default)]
    pub permissions: Vec<String>,
}

impl CreateCustomRoleRequestPrivilegesItem {
    pub fn builder() -> CreateCustomRoleRequestPrivilegesItemBuilder {
        <CreateCustomRoleRequestPrivilegesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCustomRoleRequestPrivilegesItemBuilder {
    feature: Option<String>,
    permissions: Option<Vec<String>>,
}

impl CreateCustomRoleRequestPrivilegesItemBuilder {
    pub fn feature(mut self, value: impl Into<String>) -> Self {
        self.feature = Some(value.into());
        self
    }

    pub fn permissions(mut self, value: Vec<String>) -> Self {
        self.permissions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCustomRoleRequestPrivilegesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`feature`](CreateCustomRoleRequestPrivilegesItemBuilder::feature)
    /// - [`permissions`](CreateCustomRoleRequestPrivilegesItemBuilder::permissions)
    pub fn build(self) -> Result<CreateCustomRoleRequestPrivilegesItem, BuildError> {
        Ok(CreateCustomRoleRequestPrivilegesItem {
            feature: self
                .feature
                .ok_or_else(|| BuildError::missing_field("feature"))?,
            permissions: self
                .permissions
                .ok_or_else(|| BuildError::missing_field("permissions"))?,
        })
    }
}
