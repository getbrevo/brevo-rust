pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetCustomRolesResponseRolesItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Number of users assigned to the role.
    #[serde(default)]
    pub users_count: i64,
    /// Access level per product area (for example `marketing`, `crm`, `conversation`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vertical_access: Option<HashMap<String, String>>,
}

impl GetCustomRolesResponseRolesItem {
    pub fn builder() -> GetCustomRolesResponseRolesItemBuilder {
        <GetCustomRolesResponseRolesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetCustomRolesResponseRolesItemBuilder {
    id: Option<String>,
    name: Option<String>,
    users_count: Option<i64>,
    vertical_access: Option<HashMap<String, String>>,
}

impl GetCustomRolesResponseRolesItemBuilder {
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

    pub fn vertical_access(mut self, value: HashMap<String, String>) -> Self {
        self.vertical_access = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetCustomRolesResponseRolesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](GetCustomRolesResponseRolesItemBuilder::id)
    /// - [`name`](GetCustomRolesResponseRolesItemBuilder::name)
    /// - [`users_count`](GetCustomRolesResponseRolesItemBuilder::users_count)
    pub fn build(self) -> Result<GetCustomRolesResponseRolesItem, BuildError> {
        Ok(GetCustomRolesResponseRolesItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            users_count: self
                .users_count
                .ok_or_else(|| BuildError::missing_field("users_count"))?,
            vertical_access: self.vertical_access,
        })
    }
}
