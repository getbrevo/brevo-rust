pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DatePresenceFilter {
    pub r#type: String,
    pub operator: PresenceOperator,
}

impl DatePresenceFilter {
    pub fn builder() -> DatePresenceFilterBuilder {
        <DatePresenceFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DatePresenceFilterBuilder {
    r#type: Option<String>,
    operator: Option<PresenceOperator>,
}

impl DatePresenceFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: PresenceOperator) -> Self {
        self.operator = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DatePresenceFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](DatePresenceFilterBuilder::r#type)
    /// - [`operator`](DatePresenceFilterBuilder::operator)
    pub fn build(self) -> Result<DatePresenceFilter, BuildError> {
        Ok(DatePresenceFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
        })
    }
}
