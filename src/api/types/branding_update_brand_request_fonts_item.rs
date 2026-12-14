pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateBrandRequestFontsItem {
    #[serde(default)]
    pub name: String,
    pub role: UpdateBrandRequestFontsItemRole,
    pub r#type: UpdateBrandRequestFontsItemType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

impl UpdateBrandRequestFontsItem {
    pub fn builder() -> UpdateBrandRequestFontsItemBuilder {
        <UpdateBrandRequestFontsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateBrandRequestFontsItemBuilder {
    name: Option<String>,
    role: Option<UpdateBrandRequestFontsItemRole>,
    r#type: Option<UpdateBrandRequestFontsItemType>,
    fallback: Option<String>,
    id: Option<String>,
}

impl UpdateBrandRequestFontsItemBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn role(mut self, value: UpdateBrandRequestFontsItemRole) -> Self {
        self.role = Some(value);
        self
    }

    pub fn r#type(mut self, value: UpdateBrandRequestFontsItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn fallback(mut self, value: impl Into<String>) -> Self {
        self.fallback = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateBrandRequestFontsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](UpdateBrandRequestFontsItemBuilder::name)
    /// - [`role`](UpdateBrandRequestFontsItemBuilder::role)
    /// - [`r#type`](UpdateBrandRequestFontsItemBuilder::r#type)
    pub fn build(self) -> Result<UpdateBrandRequestFontsItem, BuildError> {
        Ok(UpdateBrandRequestFontsItem {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            role: self.role.ok_or_else(|| BuildError::missing_field("role"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            fallback: self.fallback,
            id: self.id,
        })
    }
}
