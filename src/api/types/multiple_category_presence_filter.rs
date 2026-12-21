pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MultipleCategoryPresenceFilter {
    pub r#type: String,
    pub operator: PresenceOperator,
}

impl MultipleCategoryPresenceFilter {
    pub fn builder() -> MultipleCategoryPresenceFilterBuilder {
        <MultipleCategoryPresenceFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MultipleCategoryPresenceFilterBuilder {
    r#type: Option<String>,
    operator: Option<PresenceOperator>,
}

impl MultipleCategoryPresenceFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: PresenceOperator) -> Self {
        self.operator = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MultipleCategoryPresenceFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](MultipleCategoryPresenceFilterBuilder::r#type)
    /// - [`operator`](MultipleCategoryPresenceFilterBuilder::operator)
    pub fn build(self) -> Result<MultipleCategoryPresenceFilter, BuildError> {
        Ok(MultipleCategoryPresenceFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
        })
    }
}
