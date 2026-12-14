pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetCustomRolesResponse {
    /// Total number of roles.
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub current_page: i64,
    #[serde(default)]
    pub total_pages: i64,
    #[serde(default)]
    pub roles: Vec<GetCustomRolesResponseRolesItem>,
}

impl GetCustomRolesResponse {
    pub fn builder() -> GetCustomRolesResponseBuilder {
        <GetCustomRolesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetCustomRolesResponseBuilder {
    count: Option<i64>,
    current_page: Option<i64>,
    total_pages: Option<i64>,
    roles: Option<Vec<GetCustomRolesResponseRolesItem>>,
}

impl GetCustomRolesResponseBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn current_page(mut self, value: i64) -> Self {
        self.current_page = Some(value);
        self
    }

    pub fn total_pages(mut self, value: i64) -> Self {
        self.total_pages = Some(value);
        self
    }

    pub fn roles(mut self, value: Vec<GetCustomRolesResponseRolesItem>) -> Self {
        self.roles = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetCustomRolesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](GetCustomRolesResponseBuilder::count)
    /// - [`current_page`](GetCustomRolesResponseBuilder::current_page)
    /// - [`total_pages`](GetCustomRolesResponseBuilder::total_pages)
    /// - [`roles`](GetCustomRolesResponseBuilder::roles)
    pub fn build(self) -> Result<GetCustomRolesResponse, BuildError> {
        Ok(GetCustomRolesResponse {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            current_page: self
                .current_page
                .ok_or_else(|| BuildError::missing_field("current_page"))?,
            total_pages: self
                .total_pages
                .ok_or_else(|| BuildError::missing_field("total_pages"))?,
            roles: self
                .roles
                .ok_or_else(|| BuildError::missing_field("roles"))?,
        })
    }
}
