pub use crate::prelude::*;

/// The previous calendar day.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct YesterdayTimeframe {}

impl YesterdayTimeframe {
    pub fn builder() -> YesterdayTimeframeBuilder {
        <YesterdayTimeframeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct YesterdayTimeframeBuilder {}

impl YesterdayTimeframeBuilder {
    /// Consumes the builder and constructs a [`YesterdayTimeframe`].
    pub fn build(self) -> Result<YesterdayTimeframe, BuildError> {
        Ok(YesterdayTimeframe {})
    }
}
