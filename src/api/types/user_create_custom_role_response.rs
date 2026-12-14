pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateCustomRoleResponse {
    /// ID of the created role.
    #[serde(default)]
    pub id: String,
}

impl CreateCustomRoleResponse {
    pub fn builder() -> CreateCustomRoleResponseBuilder {
        <CreateCustomRoleResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCustomRoleResponseBuilder {
    id: Option<String>,
}

impl CreateCustomRoleResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateCustomRoleResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateCustomRoleResponseBuilder::id)
    pub fn build(self) -> Result<CreateCustomRoleResponse, BuildError> {
        Ok(CreateCustomRoleResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
