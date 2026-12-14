pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateWorkflowStatusResponse {
    /// True when the status changed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<bool>,
    /// Why the status was not changed, when it was not
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl UpdateWorkflowStatusResponse {
    pub fn builder() -> UpdateWorkflowStatusResponseBuilder {
        <UpdateWorkflowStatusResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWorkflowStatusResponseBuilder {
    status: Option<bool>,
    reason: Option<String>,
}

impl UpdateWorkflowStatusResponseBuilder {
    pub fn status(mut self, value: bool) -> Self {
        self.status = Some(value);
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateWorkflowStatusResponse`].
    pub fn build(self) -> Result<UpdateWorkflowStatusResponse, BuildError> {
        Ok(UpdateWorkflowStatusResponse {
            status: self.status,
            reason: self.reason,
        })
    }
}
