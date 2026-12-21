pub use crate::prelude::*;

/// A group of conditions. A contact matches the group only if it matches every condition in it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MatchAllGroup {
    /// A contact is in this group only if it matches every condition.
    #[serde(rename = "matchAll")]
    #[serde(default)]
    pub match_all: Vec<Condition>,
}

impl MatchAllGroup {
    pub fn builder() -> MatchAllGroupBuilder {
        <MatchAllGroupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MatchAllGroupBuilder {
    match_all: Option<Vec<Condition>>,
}

impl MatchAllGroupBuilder {
    pub fn match_all(mut self, value: Vec<Condition>) -> Self {
        self.match_all = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MatchAllGroup`].
    /// This method will fail if any of the following fields are not set:
    /// - [`match_all`](MatchAllGroupBuilder::match_all)
    pub fn build(self) -> Result<MatchAllGroup, BuildError> {
        Ok(MatchAllGroup {
            match_all: self
                .match_all
                .ok_or_else(|| BuildError::missing_field("match_all"))?,
        })
    }
}
