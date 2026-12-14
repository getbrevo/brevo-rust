pub use crate::prelude::*;

/// How `html` was converted. Only returned when `html` was sent. `normalizer.dropped` and `notKept` explain most of what was left out; `lost` is the safety net that catches anything else.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateTemplateResponseConversion {
    /// What the normalizer did, as in the HTML conversion. Null when `normalize` was `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalizer: Option<CreateTemplateResponseConversionNormalizer>,
    /// Safety net: what the HTML sent has and the HTML saved does not, found by comparing the two. Fix that part of the HTML and update the template with `html`. A rewritten URL (`www.x.com` saved as `https://www.x.com`) can be a false alarm. Content the editor adds, such as the unsubscribe link, is never listed. Losses explained elsewhere are usually also in `notKept` or `normalizer.dropped`. Each list holds at most 20 items and is empty when nothing was lost.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lost: Option<CreateTemplateResponseConversionLost>,
    /// What the drag-and-drop editor cannot hold, so the design leaves it out on purpose. Always returned, even when `normalize` is `false`. Content the normalizer removed while rewriting is in `normalizer.dropped`; anything missing from the saved template is in `lost`. Each list is empty when there is nothing to report and holds at most 20 items, without duplicates, in the order they appear in the HTML.
    #[serde(rename = "notKept")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_kept: Option<CreateTemplateResponseConversionNotKept>,
}

impl CreateTemplateResponseConversion {
    pub fn builder() -> CreateTemplateResponseConversionBuilder {
        <CreateTemplateResponseConversionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateTemplateResponseConversionBuilder {
    normalizer: Option<CreateTemplateResponseConversionNormalizer>,
    lost: Option<CreateTemplateResponseConversionLost>,
    not_kept: Option<CreateTemplateResponseConversionNotKept>,
}

impl CreateTemplateResponseConversionBuilder {
    pub fn normalizer(mut self, value: CreateTemplateResponseConversionNormalizer) -> Self {
        self.normalizer = Some(value);
        self
    }

    pub fn lost(mut self, value: CreateTemplateResponseConversionLost) -> Self {
        self.lost = Some(value);
        self
    }

    pub fn not_kept(mut self, value: CreateTemplateResponseConversionNotKept) -> Self {
        self.not_kept = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateTemplateResponseConversion`].
    pub fn build(self) -> Result<CreateTemplateResponseConversion, BuildError> {
        Ok(CreateTemplateResponseConversion {
            normalizer: self.normalizer,
            lost: self.lost,
            not_kept: self.not_kept,
        })
    }
}
