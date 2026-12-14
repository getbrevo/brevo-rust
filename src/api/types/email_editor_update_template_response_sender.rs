pub use crate::prelude::*;

/// Sender stored on the template. Only returned when the template has a sender.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateTemplateResponseSender {
    /// ID of the sender
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// Name shown as the sender, as stored on the template
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Email address of the sender
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

impl UpdateTemplateResponseSender {
    pub fn builder() -> UpdateTemplateResponseSenderBuilder {
        <UpdateTemplateResponseSenderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTemplateResponseSenderBuilder {
    id: Option<i64>,
    name: Option<String>,
    email: Option<String>,
}

impl UpdateTemplateResponseSenderBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateTemplateResponseSender`].
    pub fn build(self) -> Result<UpdateTemplateResponseSender, BuildError> {
        Ok(UpdateTemplateResponseSender {
            id: self.id,
            name: self.name,
            email: self.email,
        })
    }
}
