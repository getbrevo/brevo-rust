pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PropertyFilter {
    #[serde(default)]
    pub property: String,
    pub filter: EventPropertyFilter,
}

impl PropertyFilter {
    pub fn builder() -> PropertyFilterBuilder {
        <PropertyFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PropertyFilterBuilder {
    property: Option<String>,
    filter: Option<EventPropertyFilter>,
}

impl PropertyFilterBuilder {
    pub fn property(mut self, value: impl Into<String>) -> Self {
        self.property = Some(value.into());
        self
    }

    pub fn filter(mut self, value: EventPropertyFilter) -> Self {
        self.filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PropertyFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`property`](PropertyFilterBuilder::property)
    /// - [`filter`](PropertyFilterBuilder::filter)
    pub fn build(self) -> Result<PropertyFilter, BuildError> {
        Ok(PropertyFilter {
            property: self
                .property
                .ok_or_else(|| BuildError::missing_field("property"))?,
            filter: self
                .filter
                .ok_or_else(|| BuildError::missing_field("filter"))?,
        })
    }
}
