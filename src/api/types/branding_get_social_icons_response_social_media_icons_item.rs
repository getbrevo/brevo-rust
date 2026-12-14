pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSocialIconsResponseSocialMediaIconsItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(rename = "thumbnailUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
}

impl GetSocialIconsResponseSocialMediaIconsItem {
    pub fn builder() -> GetSocialIconsResponseSocialMediaIconsItemBuilder {
        <GetSocialIconsResponseSocialMediaIconsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSocialIconsResponseSocialMediaIconsItemBuilder {
    id: Option<String>,
    title: Option<String>,
    thumbnail_url: Option<String>,
}

impl GetSocialIconsResponseSocialMediaIconsItemBuilder {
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

    /// Consumes the builder and constructs a [`GetSocialIconsResponseSocialMediaIconsItem`].
    pub fn build(self) -> Result<GetSocialIconsResponseSocialMediaIconsItem, BuildError> {
        Ok(GetSocialIconsResponseSocialMediaIconsItem {
            id: self.id,
            title: self.title,
            thumbnail_url: self.thumbnail_url,
        })
    }
}
