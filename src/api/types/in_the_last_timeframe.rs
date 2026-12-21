pub use crate::prelude::*;

/// Rolling window from now minus N units until now.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct InTheLastTimeframe {
    #[serde(default)]
    pub quantity: Quantity,
    pub unit: TimeUnit,
}

impl InTheLastTimeframe {
    pub fn builder() -> InTheLastTimeframeBuilder {
        <InTheLastTimeframeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InTheLastTimeframeBuilder {
    quantity: Option<Quantity>,
    unit: Option<TimeUnit>,
}

impl InTheLastTimeframeBuilder {
    pub fn quantity(mut self, value: Quantity) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn unit(mut self, value: TimeUnit) -> Self {
        self.unit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InTheLastTimeframe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`quantity`](InTheLastTimeframeBuilder::quantity)
    /// - [`unit`](InTheLastTimeframeBuilder::unit)
    pub fn build(self) -> Result<InTheLastTimeframe, BuildError> {
        Ok(InTheLastTimeframe {
            quantity: self
                .quantity
                .ok_or_else(|| BuildError::missing_field("quantity"))?,
            unit: self.unit.ok_or_else(|| BuildError::missing_field("unit"))?,
        })
    }
}
