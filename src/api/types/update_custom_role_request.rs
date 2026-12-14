pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateCustomRoleRequest {
    /// Name of the role. Must be unique in the organization.
    #[serde(default)]
    pub name: String,
    /// Grant every feature available to the organization. When `true`, `privileges` is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_features_access: Option<bool>,
    /// Feature permissions of the role. Required when `all_features_access` is `false`. Features and permissions are the same as for inviting a user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privileges: Option<Vec<UpdateCustomRoleRequestPrivilegesItem>>,
}

impl UpdateCustomRoleRequest {
    pub fn builder() -> UpdateCustomRoleRequestBuilder {
        <UpdateCustomRoleRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCustomRoleRequestBuilder {
    name: Option<String>,
    all_features_access: Option<bool>,
    privileges: Option<Vec<UpdateCustomRoleRequestPrivilegesItem>>,
}

impl UpdateCustomRoleRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn all_features_access(mut self, value: bool) -> Self {
        self.all_features_access = Some(value);
        self
    }

    pub fn privileges(mut self, value: Vec<UpdateCustomRoleRequestPrivilegesItem>) -> Self {
        self.privileges = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateCustomRoleRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](UpdateCustomRoleRequestBuilder::name)
    pub fn build(self) -> Result<UpdateCustomRoleRequest, BuildError> {
        Ok(UpdateCustomRoleRequest {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            all_features_access: self.all_features_access,
            privileges: self.privileges,
        })
    }
}
