pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ConvertHtmlResponseNotKeptStyleRulesNotCopiedItem {
    /// - `mobile`: an `@media` rule for a screen size or device (`max-width`, `orientation`, ...). Not supported yet: the mobile layout is not kept.
    /// - `dark-mode`: an `@media (prefers-color-scheme: dark)` rule, or an Outlook.com dark mode selector (`[data-ogsc]`, `[data-ogsb]`). Not supported yet: the dark mode colours are not kept.
    /// - `pseudo-class`: a rule for a state or a part of an element (`:hover`, `:focus`, `::before`, ...). Usually nothing to do.
    /// - `font`: an `@font-face` or `@import` rule. Usually nothing to do: the design uses the editor's fonts.
    /// - `other-at-rule`: any other `@` rule (`@keyframes`, `@supports`, `@page`, an `@media` for print or every screen).
    pub reason: ConvertHtmlResponseNotKeptStyleRulesNotCopiedItemReason,
    /// Number of distinct rules. An at-rule counts once for all the rules inside it; each selector of a list counts on its own.
    #[serde(default)]
    pub count: i64,
    /// The first two rules seen, a selector (`.btn:hover`) or an at-rule with its condition (`@media (max-width:600px)`). An example longer than 80 characters is cut and ends with `…`.
    #[serde(default)]
    pub examples: Vec<String>,
}

impl ConvertHtmlResponseNotKeptStyleRulesNotCopiedItem {
    pub fn builder() -> ConvertHtmlResponseNotKeptStyleRulesNotCopiedItemBuilder {
        <ConvertHtmlResponseNotKeptStyleRulesNotCopiedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConvertHtmlResponseNotKeptStyleRulesNotCopiedItemBuilder {
    reason: Option<ConvertHtmlResponseNotKeptStyleRulesNotCopiedItemReason>,
    count: Option<i64>,
    examples: Option<Vec<String>>,
}

impl ConvertHtmlResponseNotKeptStyleRulesNotCopiedItemBuilder {
    pub fn reason(
        mut self,
        value: ConvertHtmlResponseNotKeptStyleRulesNotCopiedItemReason,
    ) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn examples(mut self, value: Vec<String>) -> Self {
        self.examples = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConvertHtmlResponseNotKeptStyleRulesNotCopiedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](ConvertHtmlResponseNotKeptStyleRulesNotCopiedItemBuilder::reason)
    /// - [`count`](ConvertHtmlResponseNotKeptStyleRulesNotCopiedItemBuilder::count)
    /// - [`examples`](ConvertHtmlResponseNotKeptStyleRulesNotCopiedItemBuilder::examples)
    pub fn build(self) -> Result<ConvertHtmlResponseNotKeptStyleRulesNotCopiedItem, BuildError> {
        Ok(ConvertHtmlResponseNotKeptStyleRulesNotCopiedItem {
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            examples: self
                .examples
                .ok_or_else(|| BuildError::missing_field("examples"))?,
        })
    }
}
