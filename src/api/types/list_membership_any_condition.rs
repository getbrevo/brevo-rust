pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListMembershipAnyCondition {
    pub r#type: String,
    pub operator: MembershipOperator,
    #[serde(rename = "listIds")]
    #[serde(default)]
    pub list_ids: Vec<i64>,
}

impl ListMembershipAnyCondition {
    pub fn builder() -> ListMembershipAnyConditionBuilder {
        <ListMembershipAnyConditionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMembershipAnyConditionBuilder {
    r#type: Option<String>,
    operator: Option<MembershipOperator>,
    list_ids: Option<Vec<i64>>,
}

impl ListMembershipAnyConditionBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn operator(mut self, value: MembershipOperator) -> Self {
        self.operator = Some(value);
        self
    }

    pub fn list_ids(mut self, value: Vec<i64>) -> Self {
        self.list_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMembershipAnyCondition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](ListMembershipAnyConditionBuilder::r#type)
    /// - [`operator`](ListMembershipAnyConditionBuilder::operator)
    /// - [`list_ids`](ListMembershipAnyConditionBuilder::list_ids)
    pub fn build(self) -> Result<ListMembershipAnyCondition, BuildError> {
        Ok(ListMembershipAnyCondition {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            list_ids: self
                .list_ids
                .ok_or_else(|| BuildError::missing_field("list_ids"))?,
        })
    }
}
