pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetBrandResponseBrandingSocialMediaLinksItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(rename = "thumbnailUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
}

impl GetBrandResponseBrandingSocialMediaLinksItem {
    pub fn builder() -> GetBrandResponseBrandingSocialMediaLinksItemBuilder {
        <GetBrandResponseBrandingSocialMediaLinksItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetBrandResponseBrandingSocialMediaLinksItemBuilder {
    id: Option<String>,
    name: Option<String>,
    url: Option<String>,
    title: Option<String>,
    thumbnail_url: Option<String>,
}

impl GetBrandResponseBrandingSocialMediaLinksItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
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

    /// Consumes the builder and constructs a [`GetBrandResponseBrandingSocialMediaLinksItem`].
    pub fn build(self) -> Result<GetBrandResponseBrandingSocialMediaLinksItem, BuildError> {
        Ok(GetBrandResponseBrandingSocialMediaLinksItem {
            id: self.id,
            name: self.name,
            url: self.url,
            title: self.title,
            thumbnail_url: self.thumbnail_url,
        })
    }
}
