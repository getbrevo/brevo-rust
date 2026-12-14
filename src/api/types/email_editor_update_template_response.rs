pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateTemplateResponse {
    /// ID of the updated template. It opens in the editor at `https://app.brevo.com/templates/email/edit/{id}`
    #[serde(default)]
    pub id: i64,
    /// URL of the template thumbnail. Only returned for `automation_template`. When the design changed, the new thumbnail can take a minute to appear.
    #[serde(rename = "thumbnailUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Sender stored on the template. Only returned when the template has a sender.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender: Option<UpdateTemplateResponseSender>,
    /// How `html` was converted. Only returned when `html` was sent. `normalizer.dropped` and `notKept` explain most of what was left out; `lost` is the safety net that catches anything else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversion: Option<UpdateTemplateResponseConversion>,
}

impl UpdateTemplateResponse {
    pub fn builder() -> UpdateTemplateResponseBuilder {
        <UpdateTemplateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTemplateResponseBuilder {
    id: Option<i64>,
    thumbnail_url: Option<String>,
    sender: Option<UpdateTemplateResponseSender>,
    conversion: Option<UpdateTemplateResponseConversion>,
}

impl UpdateTemplateResponseBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }

    pub fn sender(mut self, value: UpdateTemplateResponseSender) -> Self {
        self.sender = Some(value);
        self
    }

    pub fn conversion(mut self, value: UpdateTemplateResponseConversion) -> Self {
        self.conversion = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateTemplateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UpdateTemplateResponseBuilder::id)
    pub fn build(self) -> Result<UpdateTemplateResponse, BuildError> {
        Ok(UpdateTemplateResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            thumbnail_url: self.thumbnail_url,
            sender: self.sender,
            conversion: self.conversion,
        })
    }
}
