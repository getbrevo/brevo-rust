pub use crate::prelude::*;

/// `<style>` rules that could not be copied onto the elements, when the reader can notice it. The converter reads only `style` attributes, so the rules of a `<style>` block are first copied onto the elements they match. Rules whose loss is not visible are never listed: resets (`*`), `:link`, `:visited` and `:root` rules, email client workarounds, and rules that style no element.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateTemplateResponseConversionNotKeptStyleRules {
    /// One group per reason, in the order of `reason`. A reason with no rule is left out.
    #[serde(rename = "notCopied")]
    #[serde(default)]
    pub not_copied: Vec<UpdateTemplateResponseConversionNotKeptStyleRulesNotCopiedItem>,
    /// Why no rule at all was copied, a fixed sentence; absent when rules were copied. "A <style> block has an unclosed brace, so its rules were not copied onto the elements." (`notCopied` is then empty): close the brace and send the HTML again. The other values say the HTML is larger than 128 KiB, or that the rules could not be copied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

impl UpdateTemplateResponseConversionNotKeptStyleRules {
    pub fn builder() -> UpdateTemplateResponseConversionNotKeptStyleRulesBuilder {
        <UpdateTemplateResponseConversionNotKeptStyleRulesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTemplateResponseConversionNotKeptStyleRulesBuilder {
    not_copied: Option<Vec<UpdateTemplateResponseConversionNotKeptStyleRulesNotCopiedItem>>,
    warning: Option<String>,
}

impl UpdateTemplateResponseConversionNotKeptStyleRulesBuilder {
    pub fn not_copied(
        mut self,
        value: Vec<UpdateTemplateResponseConversionNotKeptStyleRulesNotCopiedItem>,
    ) -> Self {
        self.not_copied = Some(value);
        self
    }

    pub fn warning(mut self, value: impl Into<String>) -> Self {
        self.warning = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateTemplateResponseConversionNotKeptStyleRules`].
    /// This method will fail if any of the following fields are not set:
    /// - [`not_copied`](UpdateTemplateResponseConversionNotKeptStyleRulesBuilder::not_copied)
    pub fn build(self) -> Result<UpdateTemplateResponseConversionNotKeptStyleRules, BuildError> {
        Ok(UpdateTemplateResponseConversionNotKeptStyleRules {
            not_copied: self
                .not_copied
                .ok_or_else(|| BuildError::missing_field("not_copied"))?,
            warning: self.warning,
        })
    }
}
