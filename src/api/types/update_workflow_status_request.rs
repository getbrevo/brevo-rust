pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateWorkflowStatusRequest {
    /// active starts the automation for real contacts; pause stops new contacts from entering while the contacts already in it continue; inactive stops it, and every contact still in it leaves the automation
    pub status: UpdateWorkflowStatusRequestStatus,
}

impl UpdateWorkflowStatusRequest {
    pub fn builder() -> UpdateWorkflowStatusRequestBuilder {
        <UpdateWorkflowStatusRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateWorkflowStatusRequestBuilder {
    status: Option<UpdateWorkflowStatusRequestStatus>,
}

impl UpdateWorkflowStatusRequestBuilder {
    pub fn status(mut self, value: UpdateWorkflowStatusRequestStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateWorkflowStatusRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](UpdateWorkflowStatusRequestBuilder::status)
    pub fn build(self) -> Result<UpdateWorkflowStatusRequest, BuildError> {
        Ok(UpdateWorkflowStatusRequest {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
