pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListMembershipNoneCondition {
    pub r#type: String,
    pub operator: NoMembershipOperator,
}

impl ListMembershipNoneCondition {
    pub fn builder() -> ListMembershipNoneConditionBuilder {
        <ListMembershipNoneConditionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMembershipNoneConditionBuilder {
    r#type: Option<String>,
    operator: Option<NoMembershipOperator>,
}

impl ListMembershipNoneConditionBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: NoMembershipOperator) -> Self {
        self.operator = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMembershipNoneCondition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](ListMembershipNoneConditionBuilder::r#type)
    /// - [`operator`](ListMembershipNoneConditionBuilder::operator)
    pub fn build(self) -> Result<ListMembershipNoneCondition, BuildError> {
        Ok(ListMembershipNoneCondition {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
        })
    }
}
