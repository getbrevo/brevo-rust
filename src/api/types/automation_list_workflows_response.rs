pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListWorkflowsResponse {
    /// Number of automations that match the filters, whatever `limit` and `offset`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_workflows_count: Option<i64>,
    /// The matching automations, newest first
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflows: Option<Vec<ListWorkflowsResponseWorkflowsItem>>,
}

impl ListWorkflowsResponse {
    pub fn builder() -> ListWorkflowsResponseBuilder {
        <ListWorkflowsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListWorkflowsResponseBuilder {
    total_workflows_count: Option<i64>,
    workflows: Option<Vec<ListWorkflowsResponseWorkflowsItem>>,
}

impl ListWorkflowsResponseBuilder {
    pub fn total_workflows_count(mut self, value: i64) -> Self {
        self.total_workflows_count = Some(value);
        self
    }

    pub fn workflows(mut self, value: Vec<ListWorkflowsResponseWorkflowsItem>) -> Self {
        self.workflows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListWorkflowsResponse`].
    pub fn build(self) -> Result<ListWorkflowsResponse, BuildError> {
        Ok(ListWorkflowsResponse {
            total_workflows_count: self.total_workflows_count,
            workflows: self.workflows,
        })
    }
}
