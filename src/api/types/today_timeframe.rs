pub use crate::prelude::*;

/// The current calendar day (account timezone).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TodayTimeframe {}

impl TodayTimeframe {
    pub fn builder() -> TodayTimeframeBuilder {
        <TodayTimeframeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TodayTimeframeBuilder {}

impl TodayTimeframeBuilder {
    /// Consumes the builder and constructs a [`TodayTimeframe`].
    pub fn build(self) -> Result<TodayTimeframe, BuildError> {
        Ok(TodayTimeframe {})
    }
}
