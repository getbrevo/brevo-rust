pub use crate::prelude::*;

/// Strictly after the given day.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AfterTimeframe {
    #[serde(default)]
    pub date: NaiveDate,
}

impl AfterTimeframe {
    pub fn builder() -> AfterTimeframeBuilder {
        <AfterTimeframeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AfterTimeframeBuilder {
    date: Option<NaiveDate>,
}

impl AfterTimeframeBuilder {
    pub fn date(mut self, value: NaiveDate) -> Self {
        self.date = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AfterTimeframe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`date`](AfterTimeframeBuilder::date)
    pub fn build(self) -> Result<AfterTimeframe, BuildError> {
        Ok(AfterTimeframe {
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
        })
    }
}
