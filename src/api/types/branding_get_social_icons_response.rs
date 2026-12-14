pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSocialIconsResponse {
    #[serde(rename = "socialMediaIcons")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_media_icons: Option<Vec<GetSocialIconsResponseSocialMediaIconsItem>>,
}

impl GetSocialIconsResponse {
    pub fn builder() -> GetSocialIconsResponseBuilder {
        <GetSocialIconsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSocialIconsResponseBuilder {
    social_media_icons: Option<Vec<GetSocialIconsResponseSocialMediaIconsItem>>,
}

impl GetSocialIconsResponseBuilder {
    pub fn social_media_icons(
        mut self,
        value: Vec<GetSocialIconsResponseSocialMediaIconsItem>,
    ) -> Self {
        self.social_media_icons = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetSocialIconsResponse`].
    pub fn build(self) -> Result<GetSocialIconsResponse, BuildError> {
        Ok(GetSocialIconsResponse {
            social_media_icons: self.social_media_icons,
        })
    }
}
