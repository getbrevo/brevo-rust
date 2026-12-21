pub use crate::prelude::*;

/// Cannot be combined with `performed: false`. Defaults to atLeast 1.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Occurrence {
    pub operator: OccurrenceOperator,
    #[serde(default)]
    pub count: i64,
}

impl Occurrence {
    pub fn builder() -> OccurrenceBuilder {
        <OccurrenceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OccurrenceBuilder {
    operator: Option<OccurrenceOperator>,
    count: Option<i64>,
}

impl OccurrenceBuilder {
    pub fn operator(mut self, value: OccurrenceOperator) -> Self {
        self.operator = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Occurrence`].
    /// This method will fail if any of the following fields are not set:
    /// - [`operator`](OccurrenceBuilder::operator)
    /// - [`count`](OccurrenceBuilder::count)
    pub fn build(self) -> Result<Occurrence, BuildError> {
        Ok(Occurrence {
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
        })
    }
}
