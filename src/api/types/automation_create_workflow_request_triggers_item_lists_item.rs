pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateWorkflowRequestTriggersItemListsItem {
    /// List ID
    #[serde(default)]
    pub id: i64,
    /// List name. When it differs from the account's name, the account's name is stored and a list_name_replaced warning is returned.
    #[serde(default)]
    pub name: String,
}

impl CreateWorkflowRequestTriggersItemListsItem {
    pub fn builder() -> CreateWorkflowRequestTriggersItemListsItemBuilder {
        <CreateWorkflowRequestTriggersItemListsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWorkflowRequestTriggersItemListsItemBuilder {
    id: Option<i64>,
    name: Option<String>,
}

impl CreateWorkflowRequestTriggersItemListsItemBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateWorkflowRequestTriggersItemListsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateWorkflowRequestTriggersItemListsItemBuilder::id)
    /// - [`name`](CreateWorkflowRequestTriggersItemListsItemBuilder::name)
    pub fn build(self) -> Result<CreateWorkflowRequestTriggersItemListsItem, BuildError> {
        Ok(CreateWorkflowRequestTriggersItemListsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
