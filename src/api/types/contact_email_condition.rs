pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ContactEmailCondition {
    pub r#type: String,
    pub property: String,
    pub filter: TextFilter,
}

impl ContactEmailCondition {
    pub fn builder() -> ContactEmailConditionBuilder {
        <ContactEmailConditionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ContactEmailConditionBuilder {
    r#type: Option<String>,
    property: Option<String>,
    filter: Option<TextFilter>,
}

impl ContactEmailConditionBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn property(mut self, value: impl Into<String>) -> Self {
        self.property = Some(value.into());
        self
    }

    pub fn filter(mut self, value: TextFilter) -> Self {
        self.filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ContactEmailCondition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](ContactEmailConditionBuilder::r#type)
    /// - [`property`](ContactEmailConditionBuilder::property)
    /// - [`filter`](ContactEmailConditionBuilder::filter)
    pub fn build(self) -> Result<ContactEmailCondition, BuildError> {
        Ok(ContactEmailCondition {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            property: self
                .property
                .ok_or_else(|| BuildError::missing_field("property"))?,
            filter: self
                .filter
                .ok_or_else(|| BuildError::missing_field("filter"))?,
        })
    }
}
