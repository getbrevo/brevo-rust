pub use crate::prelude::*;

/// Safety net: what the HTML sent has and the HTML saved does not, found by comparing the two. Fix that part of the HTML and update the template with `html`. A rewritten URL (`www.x.com` saved as `https://www.x.com`) can be a false alarm. Content the editor adds, such as the unsubscribe link, is never listed. Losses explained elsewhere are usually also in `notKept` or `normalizer.dropped`. Each list holds at most 20 items and is empty when nothing was lost.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateTemplateResponseConversionLost {
    /// Visible text, with whitespace collapsed. Text of one character or only punctuation is not checked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texts: Option<Vec<String>>,
    /// Link addresses (`href`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<String>>,
    /// Image addresses (`src`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<String>>,
    /// Template tags such as `{{ params.NAME }}` or `{% if ... %}`, with inner whitespace collapsed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl UpdateTemplateResponseConversionLost {
    pub fn builder() -> UpdateTemplateResponseConversionLostBuilder {
        <UpdateTemplateResponseConversionLostBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTemplateResponseConversionLostBuilder {
    texts: Option<Vec<String>>,
    links: Option<Vec<String>>,
    images: Option<Vec<String>>,
    tags: Option<Vec<String>>,
}

impl UpdateTemplateResponseConversionLostBuilder {
    pub fn texts(mut self, value: Vec<String>) -> Self {
        self.texts = Some(value);
        self
    }

    pub fn links(mut self, value: Vec<String>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn images(mut self, value: Vec<String>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateTemplateResponseConversionLost`].
    pub fn build(self) -> Result<UpdateTemplateResponseConversionLost, BuildError> {
        Ok(UpdateTemplateResponseConversionLost {
            texts: self.texts,
            links: self.links,
            images: self.images,
            tags: self.tags,
        })
    }
}
