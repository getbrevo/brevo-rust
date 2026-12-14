pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateBrandRequestSocialMediaLinksItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub url: String,
}

impl UpdateBrandRequestSocialMediaLinksItem {
    pub fn builder() -> UpdateBrandRequestSocialMediaLinksItemBuilder {
        <UpdateBrandRequestSocialMediaLinksItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateBrandRequestSocialMediaLinksItemBuilder {
    id: Option<String>,
    name: Option<String>,
    url: Option<String>,
}

impl UpdateBrandRequestSocialMediaLinksItemBuilder {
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

    /// Consumes the builder and constructs a [`UpdateBrandRequestSocialMediaLinksItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](UpdateBrandRequestSocialMediaLinksItemBuilder::name)
    /// - [`url`](UpdateBrandRequestSocialMediaLinksItemBuilder::url)
    pub fn build(self) -> Result<UpdateBrandRequestSocialMediaLinksItem, BuildError> {
        Ok(UpdateBrandRequestSocialMediaLinksItem {
            id: self.id,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
