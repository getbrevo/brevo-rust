pub use crate::prelude::*;

/// The rules that decide which contacts are in the segment. `matchAny` lists groups combined with OR, and the `matchAll` of each group lists conditions combined with AND.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SegmentDefinition {
    /// A contact is in the segment if it matches at least one group.
    #[serde(rename = "matchAny")]
    #[serde(default)]
    pub match_any: Vec<MatchAllGroup>,
}

impl SegmentDefinition {
    pub fn builder() -> SegmentDefinitionBuilder {
        <SegmentDefinitionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionBuilder {
    match_any: Option<Vec<MatchAllGroup>>,
}

impl SegmentDefinitionBuilder {
    pub fn match_any(mut self, value: Vec<MatchAllGroup>) -> Self {
        self.match_any = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`match_any`](SegmentDefinitionBuilder::match_any)
    pub fn build(self) -> Result<SegmentDefinition, BuildError> {
        Ok(SegmentDefinition {
            match_any: self
                .match_any
                .ok_or_else(|| BuildError::missing_field("match_any"))?,
        })
    }
}
