pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetBrandResponseBrandingSocialMediaIconsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(rename = "thumbnailUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
}

impl GetBrandResponseBrandingSocialMediaIconsItem {
    pub fn builder() -> GetBrandResponseBrandingSocialMediaIconsItemBuilder {
        <GetBrandResponseBrandingSocialMediaIconsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetBrandResponseBrandingSocialMediaIconsItemBuilder {
    id: Option<String>,
    title: Option<String>,
    thumbnail_url: Option<String>,
}

impl GetBrandResponseBrandingSocialMediaIconsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetBrandResponseBrandingSocialMediaIconsItem`].
    pub fn build(self) -> Result<GetBrandResponseBrandingSocialMediaIconsItem, BuildError> {
        Ok(GetBrandResponseBrandingSocialMediaIconsItem {
            id: self.id,
            title: self.title,
            thumbnail_url: self.thumbnail_url,
        })
    }
}
