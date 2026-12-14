pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListWorkflowsResponseWorkflowsItem {
    /// ID of the automation, for `GET /automation/workflows/{workflowId}` and `PUT /automation/workflows/{workflowId}`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// Name of the automation, as shown in Brevo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// active, pause, or inactive (a draft or a stopped automation)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

impl ListWorkflowsResponseWorkflowsItem {
    pub fn builder() -> ListWorkflowsResponseWorkflowsItemBuilder {
        <ListWorkflowsResponseWorkflowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListWorkflowsResponseWorkflowsItemBuilder {
    id: Option<i64>,
    name: Option<String>,
    status: Option<String>,
}

impl ListWorkflowsResponseWorkflowsItemBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListWorkflowsResponseWorkflowsItem`].
    pub fn build(self) -> Result<ListWorkflowsResponseWorkflowsItem, BuildError> {
        Ok(ListWorkflowsResponseWorkflowsItem {
            id: self.id,
            name: self.name,
            status: self.status,
        })
    }
}
