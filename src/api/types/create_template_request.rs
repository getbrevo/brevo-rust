pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateTemplateRequest {
    /// Name of the template, as shown in the templates list. Up to 100 characters, no HTML.
    #[serde(default)]
    pub name: String,
    /// Kind of template to create. `template` for a campaign template, `automation_template` for an automation template. Defaults to `automation_template` when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CreateTemplateRequestType>,
    /// Subject line of the template
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Preview text (pre-header) shown next to the subject in the inbox
    #[serde(rename = "previewText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    /// ID of a sender of the account (see `GET /senders`). When omitted, the sender is set later in the editor; a template needs a sender before it can be sent.
    #[serde(rename = "senderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<i64>,
    /// Name shown as the sender. Defaults to the account's default sender name.
    #[serde(rename = "senderName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    /// Locale of the editor for this template. Defaults to `en`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<CreateTemplateRequestLocale>,
    /// Design of the template in the drag-and-drop editor format, as returned by the HTML conversion. Pass it unmodified: the design is not validated or repaired. Cannot be sent with `html`; to save email HTML, send it in `html` instead. When both are omitted, an empty drag-and-drop template is created.
    #[serde(rename = "newsletterContent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub newsletter_content: Option<HashMap<String, serde_json::Value>>,
    /// Email HTML to save as the template design. It is converted to a drag-and-drop design exactly like the HTML conversion (`POST /smtp/template/convert-html`), then saved as if that design had been sent in `newsletterContent`. At most 2 MiB, and not only whitespace. Cannot be sent with `newsletterContent`. The reply then has `conversion`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Only used with `html`. Rewrite the HTML into shapes the converter understands before converting it, as the HTML conversion does. Defaults to `true`; leave it on unless the HTML must be converted as written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalize: Option<bool>,
}

impl CreateTemplateRequest {
    pub fn builder() -> CreateTemplateRequestBuilder {
        <CreateTemplateRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateTemplateRequestBuilder {
    name: Option<String>,
    r#type: Option<CreateTemplateRequestType>,
    subject: Option<String>,
    preview_text: Option<String>,
    sender_id: Option<i64>,
    sender_name: Option<String>,
    locale: Option<CreateTemplateRequestLocale>,
    newsletter_content: Option<HashMap<String, serde_json::Value>>,
    html: Option<String>,
    normalize: Option<bool>,
}

impl CreateTemplateRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: CreateTemplateRequestType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn preview_text(mut self, value: impl Into<String>) -> Self {
        self.preview_text = Some(value.into());
        self
    }

    pub fn sender_id(mut self, value: i64) -> Self {
        self.sender_id = Some(value);
        self
    }

    pub fn sender_name(mut self, value: impl Into<String>) -> Self {
        self.sender_name = Some(value.into());
        self
    }

    pub fn locale(mut self, value: CreateTemplateRequestLocale) -> Self {
        self.locale = Some(value);
        self
    }

    pub fn newsletter_content(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.newsletter_content = Some(value);
        self
    }

    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.html = Some(value.into());
        self
    }

    pub fn normalize(mut self, value: bool) -> Self {
        self.normalize = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateTemplateRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateTemplateRequestBuilder::name)
    pub fn build(self) -> Result<CreateTemplateRequest, BuildError> {
        Ok(CreateTemplateRequest {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type,
            subject: self.subject,
            preview_text: self.preview_text,
            sender_id: self.sender_id,
            sender_name: self.sender_name,
            locale: self.locale,
            newsletter_content: self.newsletter_content,
            html: self.html,
            normalize: self.normalize,
        })
    }
}
