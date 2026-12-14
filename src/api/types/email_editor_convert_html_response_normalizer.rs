pub use crate::prelude::*;

/// What the normalizer did. Left out when `normalize` is `false`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConvertHtmlResponseNormalizer {
    /// The HTML was rewritten
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied: Option<bool>,
    /// Every rewrite, in order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changes: Option<Vec<ConvertHtmlResponseNormalizerChangesItem>>,
    /// Content the normalizer removed while rewriting the HTML, such as an image or a second link inside a button. Only present when `normalize` is `true`. Change that part of the HTML, for example put the image in its own row next to the button, and convert again. What the editor cannot hold at all is in `notKept`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropped: Option<Vec<ConvertHtmlResponseNormalizerDroppedItem>>,
    /// Problems still found after rewriting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining: Option<Vec<ConvertHtmlResponseNormalizerRemainingItem>>,
    /// Why the original HTML was used (larger than 128 KiB, or the normalizer failed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

impl ConvertHtmlResponseNormalizer {
    pub fn builder() -> ConvertHtmlResponseNormalizerBuilder {
        <ConvertHtmlResponseNormalizerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConvertHtmlResponseNormalizerBuilder {
    applied: Option<bool>,
    changes: Option<Vec<ConvertHtmlResponseNormalizerChangesItem>>,
    dropped: Option<Vec<ConvertHtmlResponseNormalizerDroppedItem>>,
    remaining: Option<Vec<ConvertHtmlResponseNormalizerRemainingItem>>,
    warning: Option<String>,
}

impl ConvertHtmlResponseNormalizerBuilder {
    pub fn applied(mut self, value: bool) -> Self {
        self.applied = Some(value);
        self
    }

    pub fn changes(mut self, value: Vec<ConvertHtmlResponseNormalizerChangesItem>) -> Self {
        self.changes = Some(value);
        self
    }

    pub fn dropped(mut self, value: Vec<ConvertHtmlResponseNormalizerDroppedItem>) -> Self {
        self.dropped = Some(value);
        self
    }

    pub fn remaining(mut self, value: Vec<ConvertHtmlResponseNormalizerRemainingItem>) -> Self {
        self.remaining = Some(value);
        self
    }

    pub fn warning(mut self, value: impl Into<String>) -> Self {
        self.warning = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConvertHtmlResponseNormalizer`].
    pub fn build(self) -> Result<ConvertHtmlResponseNormalizer, BuildError> {
        Ok(ConvertHtmlResponseNormalizer {
            applied: self.applied,
            changes: self.changes,
            dropped: self.dropped,
            remaining: self.remaining,
            warning: self.warning,
        })
    }
}
