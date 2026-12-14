pub use crate::prelude::*;

/// Query parameters for getWorkflow
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetWorkflowQueryRequest {
    /// `request` returns the workflow as an editable body for `PUT /automation/workflows/{workflowId}` (`version`, `request`, `templates`, `unsupported`, `preserved`) instead of the read view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

impl GetWorkflowQueryRequest {
    pub fn builder() -> GetWorkflowQueryRequestBuilder {
        <GetWorkflowQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetWorkflowQueryRequestBuilder {
    format: Option<String>,
}

impl GetWorkflowQueryRequestBuilder {
    pub fn format(mut self, value: impl Into<String>) -> Self {
        self.format = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetWorkflowQueryRequest`].
    pub fn build(self) -> Result<GetWorkflowQueryRequest, BuildError> {
        Ok(GetWorkflowQueryRequest {
            format: self.format,
        })
    }
}
