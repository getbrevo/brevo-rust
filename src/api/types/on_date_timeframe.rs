pub use crate::prelude::*;

/// That whole day.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OnDateTimeframe {
    #[serde(default)]
    pub date: NaiveDate,
}

impl OnDateTimeframe {
    pub fn builder() -> OnDateTimeframeBuilder {
        <OnDateTimeframeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnDateTimeframeBuilder {
    date: Option<NaiveDate>,
}

impl OnDateTimeframeBuilder {
    pub fn date(mut self, value: NaiveDate) -> Self {
        self.date = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OnDateTimeframe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`date`](OnDateTimeframeBuilder::date)
    pub fn build(self) -> Result<OnDateTimeframe, BuildError> {
        Ok(OnDateTimeframe {
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
        })
    }
}
