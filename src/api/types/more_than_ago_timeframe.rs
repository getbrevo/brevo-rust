pub use crate::prelude::*;

/// Earlier than now minus N units.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MoreThanAgoTimeframe {
    #[serde(default)]
    pub quantity: Quantity,
    pub unit: TimeUnit,
}

impl MoreThanAgoTimeframe {
    pub fn builder() -> MoreThanAgoTimeframeBuilder {
        <MoreThanAgoTimeframeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MoreThanAgoTimeframeBuilder {
    quantity: Option<Quantity>,
    unit: Option<TimeUnit>,
}

impl MoreThanAgoTimeframeBuilder {
    pub fn quantity(mut self, value: Quantity) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn unit(mut self, value: TimeUnit) -> Self {
        self.unit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MoreThanAgoTimeframe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`quantity`](MoreThanAgoTimeframeBuilder::quantity)
    /// - [`unit`](MoreThanAgoTimeframeBuilder::unit)
    pub fn build(self) -> Result<MoreThanAgoTimeframe, BuildError> {
        Ok(MoreThanAgoTimeframe {
            quantity: self
                .quantity
                .ok_or_else(|| BuildError::missing_field("quantity"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
        })
    }
}
