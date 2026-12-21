pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ConsentGroupMembershipNoneCondition {
    pub r#type: String,
    pub operator: NoMembershipOperator,
}

impl ConsentGroupMembershipNoneCondition {
    pub fn builder() -> ConsentGroupMembershipNoneConditionBuilder {
        <ConsentGroupMembershipNoneConditionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConsentGroupMembershipNoneConditionBuilder {
    r#type: Option<String>,
    operator: Option<NoMembershipOperator>,
}

impl ConsentGroupMembershipNoneConditionBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: NoMembershipOperator) -> Self {
        self.operator = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConsentGroupMembershipNoneCondition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](ConsentGroupMembershipNoneConditionBuilder::r#type)
    /// - [`operator`](ConsentGroupMembershipNoneConditionBuilder::operator)
    pub fn build(self) -> Result<ConsentGroupMembershipNoneCondition, BuildError> {
        Ok(ConsentGroupMembershipNoneCondition {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
        })
    }
}
