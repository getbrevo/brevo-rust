pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ConvertHtmlResponse {
    /// Format of `design`, as requested
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<ConvertHtmlResponseFormat>,
    /// The drag-and-drop design. An object when `format` is `json`; a YAML string when `format` is `yaml`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<serde_json::Value>,
    /// What the normalizer did. Left out when `normalize` is `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalizer: Option<ConvertHtmlResponseNormalizer>,
    /// What the drag-and-drop editor cannot hold, so the design leaves it out on purpose. Always returned, even when `normalize` is `false`. Content the normalizer removed while rewriting is in `normalizer.dropped`; anything missing from a saved template is in `conversion.lost` of the create or update template response. Each list is empty when there is nothing to report and holds at most 20 items, without duplicates, in the order they appear in the HTML.
    #[serde(rename = "notKept")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_kept: Option<ConvertHtmlResponseNotKept>,
}

impl ConvertHtmlResponse {
    pub fn builder() -> ConvertHtmlResponseBuilder {
        <ConvertHtmlResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConvertHtmlResponseBuilder {
    format: Option<ConvertHtmlResponseFormat>,
    design: Option<serde_json::Value>,
    normalizer: Option<ConvertHtmlResponseNormalizer>,
    not_kept: Option<ConvertHtmlResponseNotKept>,
}

impl ConvertHtmlResponseBuilder {
    pub fn format(mut self, value: ConvertHtmlResponseFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn design(mut self, value: serde_json::Value) -> Self {
        self.design = Some(value);
        self
    }

    pub fn normalizer(mut self, value: ConvertHtmlResponseNormalizer) -> Self {
        self.normalizer = Some(value);
        self
    }

    pub fn not_kept(mut self, value: ConvertHtmlResponseNotKept) -> Self {
        self.not_kept = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConvertHtmlResponse`].
    pub fn build(self) -> Result<ConvertHtmlResponse, BuildError> {
        Ok(ConvertHtmlResponse {
            format: self.format,
            design: self.design,
            normalizer: self.normalizer,
            not_kept: self.not_kept,
        })
    }
}
