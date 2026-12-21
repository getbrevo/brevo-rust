pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContactDateCondition {
    pub r#type: String,
    pub property: ContactDateProperty,
    pub filter: DateFilter,
}

impl ContactDateCondition {
    pub fn builder() -> ContactDateConditionBuilder {
        <ContactDateConditionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ContactDateConditionBuilder {
    r#type: Option<String>,
    property: Option<ContactDateProperty>,
    filter: Option<DateFilter>,
}

impl ContactDateConditionBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn property(mut self, value: ContactDateProperty) -> Self {
        self.property = Some(value);
        self
    }

    pub fn filter(mut self, value: DateFilter) -> Self {
        self.filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ContactDateCondition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](ContactDateConditionBuilder::r#type)
    /// - [`property`](ContactDateConditionBuilder::property)
    /// - [`filter`](ContactDateConditionBuilder::filter)
    pub fn build(self) -> Result<ContactDateCondition, BuildError> {
        Ok(ContactDateCondition {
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
