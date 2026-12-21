pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CategoryPresenceFilter {
    pub r#type: String,
    pub operator: PresenceOperator,
}

impl CategoryPresenceFilter {
    pub fn builder() -> CategoryPresenceFilterBuilder {
        <CategoryPresenceFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CategoryPresenceFilterBuilder {
    r#type: Option<String>,
    operator: Option<PresenceOperator>,
}

impl CategoryPresenceFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: PresenceOperator) -> Self {
        self.operator = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CategoryPresenceFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CategoryPresenceFilterBuilder::r#type)
    /// - [`operator`](CategoryPresenceFilterBuilder::operator)
    pub fn build(self) -> Result<CategoryPresenceFilter, BuildError> {
        Ok(CategoryPresenceFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
        })
    }
}
