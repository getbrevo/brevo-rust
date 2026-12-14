pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetCustomRoleResponsePrivilegesItem {
    #[serde(default)]
    pub feature: String,
    #[serde(default)]
    pub permissions: Vec<String>,
}

impl GetCustomRoleResponsePrivilegesItem {
    pub fn builder() -> GetCustomRoleResponsePrivilegesItemBuilder {
        <GetCustomRoleResponsePrivilegesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetCustomRoleResponsePrivilegesItemBuilder {
    feature: Option<String>,
    permissions: Option<Vec<String>>,
}

impl GetCustomRoleResponsePrivilegesItemBuilder {
    pub fn feature(mut self, value: impl Into<String>) -> Self {
        self.feature = Some(value.into());
        self
    }

    pub fn permissions(mut self, value: Vec<String>) -> Self {
        self.permissions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetCustomRoleResponsePrivilegesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`feature`](GetCustomRoleResponsePrivilegesItemBuilder::feature)
    /// - [`permissions`](GetCustomRoleResponsePrivilegesItemBuilder::permissions)
    pub fn build(self) -> Result<GetCustomRoleResponsePrivilegesItem, BuildError> {
        Ok(GetCustomRoleResponsePrivilegesItem {
            feature: self
                .feature
                .ok_or_else(|| BuildError::missing_field("feature"))?,
            permissions: self
                .permissions
                .ok_or_else(|| BuildError::missing_field("permissions"))?,
        })
    }
}
