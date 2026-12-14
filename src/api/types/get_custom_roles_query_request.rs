pub use crate::prelude::*;

/// Query parameters for getCustomRoles
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetCustomRolesQueryRequest {
    /// Page number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Number of roles per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Filter roles by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl GetCustomRolesQueryRequest {
    pub fn builder() -> GetCustomRolesQueryRequestBuilder {
        <GetCustomRolesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetCustomRolesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
    search: Option<String>,
}

impl GetCustomRolesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetCustomRolesQueryRequest`].
    pub fn build(self) -> Result<GetCustomRolesQueryRequest, BuildError> {
        Ok(GetCustomRolesQueryRequest {
            page: self.page,
            limit: self.limit,
            search: self.search,
        })
    }
}
