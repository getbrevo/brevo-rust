pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TagFilter {
    pub operator: IdFilterOperator,
    #[serde(default)]
    pub values: Vec<String>,
}

impl TagFilter {
    pub fn builder() -> TagFilterBuilder {
        <TagFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TagFilterBuilder {
    operator: Option<IdFilterOperator>,
    values: Option<Vec<String>>,
}

impl TagFilterBuilder {
    pub fn operator(mut self, value: IdFilterOperator) -> Self {
        self.operator = Some(value);
        self
    }

    pub fn values(mut self, value: Vec<String>) -> Self {
        self.values = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TagFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`operator`](TagFilterBuilder::operator)
    /// - [`values`](TagFilterBuilder::values)
    pub fn build(self) -> Result<TagFilter, BuildError> {
        Ok(TagFilter {
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            values: self
                .values
                .ok_or_else(|| BuildError::missing_field("values"))?,
        })
    }
}
