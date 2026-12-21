pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct NumberPresenceFilter {
    pub r#type: String,
    pub operator: PresenceOperator,
}

impl NumberPresenceFilter {
    pub fn builder() -> NumberPresenceFilterBuilder {
        <NumberPresenceFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NumberPresenceFilterBuilder {
    r#type: Option<String>,
    operator: Option<PresenceOperator>,
}

impl NumberPresenceFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: PresenceOperator) -> Self {
        self.operator = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NumberPresenceFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](NumberPresenceFilterBuilder::r#type)
    /// - [`operator`](NumberPresenceFilterBuilder::operator)
    pub fn build(self) -> Result<NumberPresenceFilter, BuildError> {
        Ok(NumberPresenceFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
        })
    }
}
