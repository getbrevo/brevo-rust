pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ConsentGroupMembershipAnyCondition {
    pub r#type: String,
    pub operator: MembershipOperator,
    #[serde(rename = "consentGroupIds")]
    #[serde(default)]
    pub consent_group_ids: Vec<i64>,
}

impl ConsentGroupMembershipAnyCondition {
    pub fn builder() -> ConsentGroupMembershipAnyConditionBuilder {
        <ConsentGroupMembershipAnyConditionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConsentGroupMembershipAnyConditionBuilder {
    r#type: Option<String>,
    operator: Option<MembershipOperator>,
    consent_group_ids: Option<Vec<i64>>,
}

impl ConsentGroupMembershipAnyConditionBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: MembershipOperator) -> Self {
        self.operator = Some(value);
        self
    }

    pub fn consent_group_ids(mut self, value: Vec<i64>) -> Self {
        self.consent_group_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConsentGroupMembershipAnyCondition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](ConsentGroupMembershipAnyConditionBuilder::r#type)
    /// - [`operator`](ConsentGroupMembershipAnyConditionBuilder::operator)
    /// - [`consent_group_ids`](ConsentGroupMembershipAnyConditionBuilder::consent_group_ids)
    pub fn build(self) -> Result<ConsentGroupMembershipAnyCondition, BuildError> {
        Ok(ConsentGroupMembershipAnyCondition {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            consent_group_ids: self
                .consent_group_ids
                .ok_or_else(|| BuildError::missing_field("consent_group_ids"))?,
        })
    }
}
