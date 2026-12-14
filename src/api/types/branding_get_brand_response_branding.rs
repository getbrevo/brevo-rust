pub use crate::prelude::*;

/// The brand kit
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetBrandResponseBranding {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// URL of the logo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
    /// Brand colors, as `#RRGGBB`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fonts: Option<Vec<GetBrandResponseBrandingFontsItem>>,
    #[serde(rename = "socialMediaLinks")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_media_links: Option<Vec<GetBrandResponseBrandingSocialMediaLinksItem>>,
    #[serde(rename = "socialMediaIcons")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_media_icons: Option<Vec<GetBrandResponseBrandingSocialMediaIconsItem>>,
    /// The kit was filled from a website lookup
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched: Option<bool>,
    #[serde(rename = "updatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub updated_at: Option<DateTime<FixedOffset>>,
}

impl GetBrandResponseBranding {
    pub fn builder() -> GetBrandResponseBrandingBuilder {
        <GetBrandResponseBrandingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetBrandResponseBrandingBuilder {
    name: Option<String>,
    domain: Option<String>,
    description: Option<String>,
    logo: Option<String>,
    colors: Option<Vec<String>>,
    fonts: Option<Vec<GetBrandResponseBrandingFontsItem>>,
    social_media_links: Option<Vec<GetBrandResponseBrandingSocialMediaLinksItem>>,
    social_media_icons: Option<Vec<GetBrandResponseBrandingSocialMediaIconsItem>>,
    fetched: Option<bool>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl GetBrandResponseBrandingBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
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

    pub fn fonts(mut self, value: Vec<GetBrandResponseBrandingFontsItem>) -> Self {
        self.fonts = Some(value);
        self
    }

    pub fn social_media_links(
        mut self,
        value: Vec<GetBrandResponseBrandingSocialMediaLinksItem>,
    ) -> Self {
        self.social_media_links = Some(value);
        self
    }

    pub fn social_media_icons(
        mut self,
        value: Vec<GetBrandResponseBrandingSocialMediaIconsItem>,
    ) -> Self {
        self.social_media_icons = Some(value);
        self
    }

    pub fn fetched(mut self, value: bool) -> Self {
        self.fetched = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetBrandResponseBranding`].
    pub fn build(self) -> Result<GetBrandResponseBranding, BuildError> {
        Ok(GetBrandResponseBranding {
            name: self.name,
            domain: self.domain,
            description: self.description,
            logo: self.logo,
            colors: self.colors,
            fonts: self.fonts,
            social_media_links: self.social_media_links,
            social_media_icons: self.social_media_icons,
            fetched: self.fetched,
            updated_at: self.updated_at,
        })
    }
}
