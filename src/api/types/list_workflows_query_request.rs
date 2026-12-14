pub use crate::prelude::*;

/// Query parameters for listWorkflows
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListWorkflowsQueryRequest {
    /// Optional. Part of the automation's name, case-insensitive (for example "welcome" finds "Welcome series"). A value made only of digits also matches the automation with that ID. 1 to 255 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional. Only automations with this status. active, pause, or inactive (a draft or a stopped automation).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ListWorkflowsRequestStatus>,
    /// Optional. Number of automations to return, 1 to 100 (default 50). If `total_workflows_count` is larger than the number returned, page with `offset` or narrow with `name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Optional. Number of matching automations to skip, for paging with `limit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Optional. Comma-separated object types that start the automation, as the Brevo automation list filters them (`contacts` for automations on contacts). Usually leave it out.
    #[serde(rename = "triggerTypes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_types: Option<String>,
}

impl ListWorkflowsQueryRequest {
    pub fn builder() -> ListWorkflowsQueryRequestBuilder {
        <ListWorkflowsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListWorkflowsQueryRequestBuilder {
    name: Option<String>,
    status: Option<ListWorkflowsRequestStatus>,
    limit: Option<i64>,
    offset: Option<i64>,
    trigger_types: Option<String>,
}

impl ListWorkflowsQueryRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn status(mut self, value: ListWorkflowsRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    pub fn trigger_types(mut self, value: impl Into<String>) -> Self {
        self.trigger_types = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListWorkflowsQueryRequest`].
    pub fn build(self) -> Result<ListWorkflowsQueryRequest, BuildError> {
        Ok(ListWorkflowsQueryRequest {
            name: self.name,
            status: self.status,
            limit: self.limit,
            offset: self.offset,
            trigger_types: self.trigger_types,
        })
    }
}
