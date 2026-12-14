pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateTemplateResponse {
    /// ID of the created template. It opens in the editor at `https://app.brevo.com/templates/email/edit/{id}`
    #[serde(default)]
    pub id: i64,
    /// URL of the template thumbnail. Only returned for `automation_template`.
    #[serde(rename = "thumbnailUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Sender stored on the template. Only returned when the template has a sender.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender: Option<CreateTemplateResponseSender>,
    /// How `html` was converted. Only returned when `html` was sent. `normalizer.dropped` and `notKept` explain most of what was left out; `lost` is the safety net that catches anything else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversion: Option<CreateTemplateResponseConversion>,
}

impl CreateTemplateResponse {
    pub fn builder() -> CreateTemplateResponseBuilder {
        <CreateTemplateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateTemplateResponseBuilder {
    id: Option<i64>,
    thumbnail_url: Option<String>,
    sender: Option<CreateTemplateResponseSender>,
    conversion: Option<CreateTemplateResponseConversion>,
}

impl CreateTemplateResponseBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }

    pub fn sender(mut self, value: CreateTemplateResponseSender) -> Self {
        self.sender = Some(value);
        self
    }

    pub fn conversion(mut self, value: CreateTemplateResponseConversion) -> Self {
        self.conversion = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateTemplateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CreateTemplateResponseBuilder::id)
    pub fn build(self) -> Result<CreateTemplateResponse, BuildError> {
        Ok(CreateTemplateResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            thumbnail_url: self.thumbnail_url,
            sender: self.sender,
            conversion: self.conversion,
        })
    }
}
