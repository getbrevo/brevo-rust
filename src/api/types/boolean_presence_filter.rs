pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BooleanPresenceFilter {
    pub r#type: String,
    pub operator: PresenceOperator,
}

impl BooleanPresenceFilter {
    pub fn builder() -> BooleanPresenceFilterBuilder {
        <BooleanPresenceFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BooleanPresenceFilterBuilder {
    r#type: Option<String>,
    operator: Option<PresenceOperator>,
}

impl BooleanPresenceFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: PresenceOperator) -> Self {
        self.operator = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BooleanPresenceFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](BooleanPresenceFilterBuilder::r#type)
    /// - [`operator`](BooleanPresenceFilterBuilder::operator)
    pub fn build(self) -> Result<BooleanPresenceFilter, BuildError> {
        Ok(BooleanPresenceFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
        })
    }
}
