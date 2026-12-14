pub use crate::prelude::*;

/// What the normalizer did, as in the HTML conversion. Null when `normalize` was `false`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateTemplateResponseConversionNormalizer {
    /// The HTML was rewritten
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied: Option<bool>,
    /// Every rewrite, in order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changes: Option<Vec<UpdateTemplateResponseConversionNormalizerChangesItem>>,
    /// Content the normalizer removed while rewriting the HTML, such as an image or a second link inside a button. Only present when `normalize` is `true`. Change that part of the HTML, for example put the image in its own row next to the button, and update the template with `html` again. What the editor cannot hold at all is in `notKept`; anything missing from the saved template is in `lost`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropped: Option<Vec<UpdateTemplateResponseConversionNormalizerDroppedItem>>,
    /// Problems still found after rewriting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining: Option<Vec<UpdateTemplateResponseConversionNormalizerRemainingItem>>,
    /// Why the original HTML was used (larger than 128 KiB, or the normalizer failed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

impl UpdateTemplateResponseConversionNormalizer {
    pub fn builder() -> UpdateTemplateResponseConversionNormalizerBuilder {
        <UpdateTemplateResponseConversionNormalizerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTemplateResponseConversionNormalizerBuilder {
    applied: Option<bool>,
    changes: Option<Vec<UpdateTemplateResponseConversionNormalizerChangesItem>>,
    dropped: Option<Vec<UpdateTemplateResponseConversionNormalizerDroppedItem>>,
    remaining: Option<Vec<UpdateTemplateResponseConversionNormalizerRemainingItem>>,
    warning: Option<String>,
}

impl UpdateTemplateResponseConversionNormalizerBuilder {
    pub fn applied(mut self, value: bool) -> Self {
        self.applied = Some(value);
        self
    }

    pub fn changes(
        mut self,
        value: Vec<UpdateTemplateResponseConversionNormalizerChangesItem>,
    ) -> Self {
        self.changes = Some(value);
        self
    }

    pub fn dropped(
        mut self,
        value: Vec<UpdateTemplateResponseConversionNormalizerDroppedItem>,
    ) -> Self {
        self.dropped = Some(value);
        self
    }

    pub fn remaining(
        mut self,
        value: Vec<UpdateTemplateResponseConversionNormalizerRemainingItem>,
    ) -> Self {
        self.remaining = Some(value);
        self
    }

    pub fn warning(mut self, value: impl Into<String>) -> Self {
        self.warning = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateTemplateResponseConversionNormalizer`].
    pub fn build(self) -> Result<UpdateTemplateResponseConversionNormalizer, BuildError> {
        Ok(UpdateTemplateResponseConversionNormalizer {
            applied: self.applied,
            changes: self.changes,
            dropped: self.dropped,
            remaining: self.remaining,
            warning: self.warning,
        })
    }
}
