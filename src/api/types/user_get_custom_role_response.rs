pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetCustomRoleResponse {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub users_count: i64,
    #[serde(default)]
    pub privileges: Vec<GetCustomRoleResponsePrivilegesItem>,
}

impl GetCustomRoleResponse {
    pub fn builder() -> GetCustomRoleResponseBuilder {
        <GetCustomRoleResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetCustomRoleResponseBuilder {
    id: Option<String>,
    name: Option<String>,
    users_count: Option<i64>,
    privileges: Option<Vec<GetCustomRoleResponsePrivilegesItem>>,
}

impl GetCustomRoleResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn users_count(mut self, value: i64) -> Self {
        self.users_count = Some(value);
        self
    }

    pub fn privileges(mut self, value: Vec<GetCustomRoleResponsePrivilegesItem>) -> Self {
        self.privileges = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetCustomRoleResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](GetCustomRoleResponseBuilder::id)
    /// - [`name`](GetCustomRoleResponseBuilder::name)
    /// - [`users_count`](GetCustomRoleResponseBuilder::users_count)
    /// - [`privileges`](GetCustomRoleResponseBuilder::privileges)
    pub fn build(self) -> Result<GetCustomRoleResponse, BuildError> {
        Ok(GetCustomRoleResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            users_count: self
                .users_count
                .ok_or_else(|| BuildError::missing_field("users_count"))?,
            privileges: self
                .privileges
                .ok_or_else(|| BuildError::missing_field("privileges"))?,
        })
    }
}
