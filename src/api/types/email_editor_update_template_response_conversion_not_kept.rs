pub use crate::prelude::*;

/// What the drag-and-drop editor cannot hold, so the design leaves it out on purpose. Always returned, even when `normalize` is `false`. Content the normalizer removed while rewriting is in `normalizer.dropped`; anything missing from the saved template is in `lost`. Each list is empty when there is nothing to report and holds at most 20 items, without duplicates, in the order they appear in the HTML.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateTemplateResponseConversionNotKept {
    /// `<style>` rules that could not be copied onto the elements, when the reader can notice it. The converter reads only `style` attributes, so the rules of a `<style>` block are first copied onto the elements they match. Rules whose loss is not visible are never listed: resets (`*`), `:link`, `:visited` and `:root` rules, email client workarounds, and rules that style no element.
    #[serde(rename = "styleRules")]
    #[serde(default)]
    pub style_rules: UpdateTemplateResponseConversionNotKeptStyleRules,
    /// Hidden text, usually the inbox preview line (preheader); the converter removes elements hidden with `display:none`. Set it as the template's `previewText` instead. Whitespace is collapsed and template tags are kept as written. Elements without text, such as a tracking pixel, are not listed.
    #[serde(default)]
    pub hidden: Vec<String>,
    /// Content shown only in Outlook, in conditional comments such as `<!--[if mso]>...<![endif]-->`; the converter removes every comment. If it matters, move it into the normal HTML and send it again. Content shown to other clients (`<!--[if !mso]><!-->...<!--<![endif]-->`) is kept. Blocks that hold only layout or repeat kept content (the VML copy of a button) are not listed; a block with images but no text is listed as `Outlook-only image: <src>`.
    #[serde(rename = "outlookOnly")]
    #[serde(default)]
    pub outlook_only: Vec<String>,
}

impl UpdateTemplateResponseConversionNotKept {
    pub fn builder() -> UpdateTemplateResponseConversionNotKeptBuilder {
        <UpdateTemplateResponseConversionNotKeptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTemplateResponseConversionNotKeptBuilder {
    style_rules: Option<UpdateTemplateResponseConversionNotKeptStyleRules>,
    hidden: Option<Vec<String>>,
    outlook_only: Option<Vec<String>>,
}

impl UpdateTemplateResponseConversionNotKeptBuilder {
    pub fn style_rules(mut self, value: UpdateTemplateResponseConversionNotKeptStyleRules) -> Self {
        self.style_rules = Some(value);
        self
    }

    pub fn hidden(mut self, value: Vec<String>) -> Self {
        self.hidden = Some(value);
        self
    }

    pub fn outlook_only(mut self, value: Vec<String>) -> Self {
        self.outlook_only = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateTemplateResponseConversionNotKept`].
    /// This method will fail if any of the following fields are not set:
    /// - [`style_rules`](UpdateTemplateResponseConversionNotKeptBuilder::style_rules)
    /// - [`hidden`](UpdateTemplateResponseConversionNotKeptBuilder::hidden)
    /// - [`outlook_only`](UpdateTemplateResponseConversionNotKeptBuilder::outlook_only)
    pub fn build(self) -> Result<UpdateTemplateResponseConversionNotKept, BuildError> {
        Ok(UpdateTemplateResponseConversionNotKept {
            style_rules: self
                .style_rules
                .ok_or_else(|| BuildError::missing_field("style_rules"))?,
            hidden: self
                .hidden
                .ok_or_else(|| BuildError::missing_field("hidden"))?,
            outlook_only: self
                .outlook_only
                .ok_or_else(|| BuildError::missing_field("outlook_only"))?,
        })
    }
}
