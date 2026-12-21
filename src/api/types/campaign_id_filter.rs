pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CampaignIdFilter {
    pub operator: IdFilterOperator,
    #[serde(default)]
    pub values: Vec<i64>,
}

impl CampaignIdFilter {
    pub fn builder() -> CampaignIdFilterBuilder {
        <CampaignIdFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignIdFilterBuilder {
    operator: Option<IdFilterOperator>,
    values: Option<Vec<i64>>,
}

impl CampaignIdFilterBuilder {
    pub fn operator(mut self, value: IdFilterOperator) -> Self {
        self.operator = Some(value);
        self
    }

    pub fn values(mut self, value: Vec<i64>) -> Self {
        self.values = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CampaignIdFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`operator`](CampaignIdFilterBuilder::operator)
    /// - [`values`](CampaignIdFilterBuilder::values)
    pub fn build(self) -> Result<CampaignIdFilter, BuildError> {
        Ok(CampaignIdFilter {
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            values: self
                .values
                .ok_or_else(|| BuildError::missing_field("values"))?,
        })
    }
}
