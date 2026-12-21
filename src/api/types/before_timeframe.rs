pub use crate::prelude::*;

/// Strictly before the given day.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BeforeTimeframe {
    #[serde(default)]
    pub date: NaiveDate,
}

impl BeforeTimeframe {
    pub fn builder() -> BeforeTimeframeBuilder {
        <BeforeTimeframeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BeforeTimeframeBuilder {
    date: Option<NaiveDate>,
}

impl BeforeTimeframeBuilder {
    pub fn date(mut self, value: NaiveDate) -> Self {
        self.date = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BeforeTimeframe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`date`](BeforeTimeframeBuilder::date)
    pub fn build(self) -> Result<BeforeTimeframe, BuildError> {
        Ok(BeforeTimeframe {
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
        })
    }
}
