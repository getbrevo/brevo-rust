pub use crate::prelude::*;

/// Inclusive of both days; `from` must not be after `to`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BetweenTimeframe {
    #[serde(default)]
    pub from: NaiveDate,
    #[serde(default)]
    pub to: NaiveDate,
}

impl BetweenTimeframe {
    pub fn builder() -> BetweenTimeframeBuilder {
        <BetweenTimeframeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BetweenTimeframeBuilder {
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
}

impl BetweenTimeframeBuilder {
    pub fn from(mut self, value: NaiveDate) -> Self {
        self.from = Some(value);
        self
    }

    pub fn to(mut self, value: NaiveDate) -> Self {
        self.to = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BetweenTimeframe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`from`](BetweenTimeframeBuilder::from)
    /// - [`to`](BetweenTimeframeBuilder::to)
    pub fn build(self) -> Result<BetweenTimeframe, BuildError> {
        Ok(BetweenTimeframe {
            from: self.from.ok_or_else(|| BuildError::missing_field("from"))?,
            to: self.to.ok_or_else(|| BuildError::missing_field("to"))?,
        })
    }
}
