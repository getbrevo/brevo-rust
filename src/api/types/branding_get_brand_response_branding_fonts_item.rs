pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetBrandResponseBrandingFontsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<GetBrandResponseBrandingFontsItemRole>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<GetBrandResponseBrandingFontsItemType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

impl GetBrandResponseBrandingFontsItem {
    pub fn builder() -> GetBrandResponseBrandingFontsItemBuilder {
        <GetBrandResponseBrandingFontsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetBrandResponseBrandingFontsItemBuilder {
    name: Option<String>,
    role: Option<GetBrandResponseBrandingFontsItemRole>,
    r#type: Option<GetBrandResponseBrandingFontsItemType>,
    fallback: Option<String>,
    id: Option<String>,
}

impl GetBrandResponseBrandingFontsItemBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn role(mut self, value: GetBrandResponseBrandingFontsItemRole) -> Self {
        self.role = Some(value);
        self
    }

    pub fn r#type(mut self, value: GetBrandResponseBrandingFontsItemType) -> Self {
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

    /// Consumes the builder and constructs a [`GetBrandResponseBrandingFontsItem`].
    pub fn build(self) -> Result<GetBrandResponseBrandingFontsItem, BuildError> {
        Ok(GetBrandResponseBrandingFontsItem {
            name: self.name,
            role: self.role,
            r#type: self.r#type,
            fallback: self.fallback,
            id: self.id,
        })
    }
}
