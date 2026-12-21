pub use crate::prelude::*;

/// `fromDaysAgo` must be greater than `toDaysAgo`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BetweenDaysAgoTimeframe {
    #[serde(rename = "fromDaysAgo")]
    #[serde(default)]
    pub from_days_ago: i64,
    #[serde(rename = "toDaysAgo")]
    #[serde(default)]
    pub to_days_ago: i64,
}

impl BetweenDaysAgoTimeframe {
    pub fn builder() -> BetweenDaysAgoTimeframeBuilder {
        <BetweenDaysAgoTimeframeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BetweenDaysAgoTimeframeBuilder {
    from_days_ago: Option<i64>,
    to_days_ago: Option<i64>,
}

impl BetweenDaysAgoTimeframeBuilder {
    pub fn from_days_ago(mut self, value: i64) -> Self {
        self.from_days_ago = Some(value);
        self
    }

    pub fn to_days_ago(mut self, value: i64) -> Self {
        self.to_days_ago = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BetweenDaysAgoTimeframe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from_days_ago`](BetweenDaysAgoTimeframeBuilder::from_days_ago)
    /// - [`to_days_ago`](BetweenDaysAgoTimeframeBuilder::to_days_ago)
    pub fn build(self) -> Result<BetweenDaysAgoTimeframe, BuildError> {
        Ok(BetweenDaysAgoTimeframe {
            from_days_ago: self
                .from_days_ago
                .ok_or_else(|| BuildError::missing_field("from_days_ago"))?,
            to_days_ago: self
                .to_days_ago
                .ok_or_else(|| BuildError::missing_field("to_days_ago"))?,
        })
    }
}
