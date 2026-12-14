pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateBrandRequest {
    /// The one part of the kit to change: `logo`, `colors`, `socialMediaLinks` or `fonts`. Only that field is saved and the rest of the kit is kept. Set it whenever only one part changes. Leave it out only to replace the whole kit,: logo, colors and fonts that are not sent are emptied, and social links are removed.
    #[serde(rename = "partialUpdateField")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partial_update_field: Option<UpdateBrandRequestPartialUpdateField>,
    /// URL of the logo image, or an empty string for no logo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
    /// Brand colors. Each one exactly `#RRGGBB` (six hex digits, for example `#FF6A00`); `#FFF` or `rgb(...)` is refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<Vec<String>>,
    /// Brand fonts. Each item is `{name, role, type, fallback?, id?}`. `role` is `paragraph` or `headings`. `type` is `standard`, `webfont` or `custom`. A `standard` font's `name` must be one of Arial, Arial Black, Comic Sans MS, Courier New, Georgia, Impact, Lucida Sans Unicode, Palatino, Tahoma, Times New Roman, Trebuchet MS, Verdana. A `webfont` must be in Brevo's web font list. `webfont` and `custom` fonts need a `fallback` from the standard list; a `custom` font needs the `id` of a font uploaded to the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fonts: Option<Vec<UpdateBrandRequestFontsItem>>,
    /// Social links. Each item is `{name, url, id?}`. `name` is one of facebook, twitter, youtube, instagram, linkedin, gplus, flickr, pinterest, vimeo, website, xing, archello, apple-music, bandcamp, deezer, discord, github, goodreads, houzz, line, medium, messenger, mixcloud, reddit, rss, skype, snapchat, soundcloud, spotify, telegram, tiktok, tripadvisor, whatsapp, link, wordpress, twitch, or `custom-icon` (which needs the `id` of an existing custom icon, see `GET /branding/social-icons`). `url` is an `http(s)://` link, a `mailto:` address or a `tel:` number.
    #[serde(rename = "socialMediaLinks")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_media_links: Option<Vec<UpdateBrandRequestSocialMediaLinksItem>>,
}

impl UpdateBrandRequest {
    pub fn builder() -> UpdateBrandRequestBuilder {
        <UpdateBrandRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateBrandRequestBuilder {
    partial_update_field: Option<UpdateBrandRequestPartialUpdateField>,
    logo: Option<String>,
    colors: Option<Vec<String>>,
    fonts: Option<Vec<UpdateBrandRequestFontsItem>>,
    social_media_links: Option<Vec<UpdateBrandRequestSocialMediaLinksItem>>,
}

impl UpdateBrandRequestBuilder {
    pub fn partial_update_field(mut self, value: UpdateBrandRequestPartialUpdateField) -> Self {
        self.partial_update_field = Some(value);
        self
    }

    pub fn logo(mut self, value: impl Into<String>) -> Self {
        self.logo = Some(value.into());
        self
    }

    pub fn colors(mut self, value: Vec<String>) -> Self {
        self.colors = Some(value);
        self
    }

    pub fn fonts(mut self, value: Vec<UpdateBrandRequestFontsItem>) -> Self {
        self.fonts = Some(value);
        self
    }

    pub fn social_media_links(
        mut self,
        value: Vec<UpdateBrandRequestSocialMediaLinksItem>,
    ) -> Self {
        self.social_media_links = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateBrandRequest`].
    pub fn build(self) -> Result<UpdateBrandRequest, BuildError> {
        Ok(UpdateBrandRequest {
            partial_update_field: self.partial_update_field,
            logo: self.logo,
            colors: self.colors,
            fonts: self.fonts,
            social_media_links: self.social_media_links,
        })
    }
}
