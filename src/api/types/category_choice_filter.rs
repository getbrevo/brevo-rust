pub use crate::prelude::*;

/// `values` are option ids.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CategoryChoiceFilter {
    pub r#type: String,
    pub operator: ChoiceOperator,
    #[serde(default)]
    pub values: Vec<String>,
}

impl CategoryChoiceFilter {
    pub fn builder() -> CategoryChoiceFilterBuilder {
        <CategoryChoiceFilterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CategoryChoiceFilterBuilder {
    r#type: Option<String>,
    operator: Option<ChoiceOperator>,
    values: Option<Vec<String>>,
}

impl CategoryChoiceFilterBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: ChoiceOperator) -> Self {
        self.operator = Some(value);
        self
    }

    pub fn values(mut self, value: Vec<String>) -> Self {
        self.values = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CategoryChoiceFilter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CategoryChoiceFilterBuilder::r#type)
    /// - [`operator`](CategoryChoiceFilterBuilder::operator)
    /// - [`values`](CategoryChoiceFilterBuilder::values)
    pub fn build(self) -> Result<CategoryChoiceFilter, BuildError> {
        Ok(CategoryChoiceFilter {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            values: self
                .values
                .ok_or_else(|| BuildError::missing_field("values"))?,
        })
    }
}
