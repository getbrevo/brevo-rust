pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpsertSocialIconRequest {
    /// ID of an existing custom icon to update. Leave it out to add a new icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Name of the icon. 1 to 50 letters, digits, spaces, `_` or `-`, starting with a letter or digit.
    #[serde(default)]
    pub title: String,
    /// URL of the icon image. It is shown in the account's emails.
    #[serde(rename = "thumbnailUrl")]
    #[serde(default)]
    pub thumbnail_url: String,
}

impl UpsertSocialIconRequest {
    pub fn builder() -> UpsertSocialIconRequestBuilder {
        <UpsertSocialIconRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpsertSocialIconRequestBuilder {
    id: Option<String>,
    title: Option<String>,
    thumbnail_url: Option<String>,
}

impl UpsertSocialIconRequestBuilder {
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

    /// Consumes the builder and constructs a [`UpsertSocialIconRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`title`](UpsertSocialIconRequestBuilder::title)
    /// - [`thumbnail_url`](UpsertSocialIconRequestBuilder::thumbnail_url)
    pub fn build(self) -> Result<UpsertSocialIconRequest, BuildError> {
        Ok(UpsertSocialIconRequest {
            id: self.id,
            title: self
                .title
                .ok_or_else(|| BuildError::missing_field("title"))?,
            thumbnail_url: self
                .thumbnail_url
                .ok_or_else(|| BuildError::missing_field("thumbnail_url"))?,
        })
    }
}
