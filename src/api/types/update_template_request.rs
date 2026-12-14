pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateTemplateRequest {
    /// New name of the template, as shown in the templates list. Up to 100 characters, no HTML. Cannot be empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New subject line of the template
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// New preview text (pre-header) shown next to the subject in the inbox
    #[serde(rename = "previewText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    /// ID of a sender of the account (see `GET /senders`)
    #[serde(rename = "senderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<i64>,
    /// New name shown as the sender. An empty value resets it to the account's default sender name.
    #[serde(rename = "senderName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    /// Locale of the editor for this template
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<UpdateTemplateRequestLocale>,
    /// New design of the template in the drag-and-drop editor format, as returned by the HTML conversion. It replaces the whole design, so send the complete design, not only the changed blocks. Pass it unmodified: the design is not validated or repaired. Only for drag-and-drop templates without an A/B test or multiple languages. Cannot be sent with `html`; to save email HTML, send it in `html` instead.
    #[serde(rename = "newsletterContent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub newsletter_content: Option<HashMap<String, serde_json::Value>>,
    /// Email HTML to save as the template design. It is converted to a drag-and-drop design exactly like the HTML conversion (`POST /smtp/template/convert-html`), and that design replaces the whole design exactly like `newsletterContent`, with the same restrictions. At most 2 MiB, and not only whitespace. Cannot be sent with `newsletterContent`. The reply then has `conversion`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Only used with `html`. Rewrite the HTML into shapes the converter understands before converting it, as the HTML conversion does. Defaults to `true`; leave it on unless the HTML must be converted as written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalize: Option<bool>,
}

impl UpdateTemplateRequest {
    pub fn builder() -> UpdateTemplateRequestBuilder {
        <UpdateTemplateRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTemplateRequestBuilder {
    name: Option<String>,
    subject: Option<String>,
    preview_text: Option<String>,
    sender_id: Option<i64>,
    sender_name: Option<String>,
    locale: Option<UpdateTemplateRequestLocale>,
    newsletter_content: Option<HashMap<String, serde_json::Value>>,
    html: Option<String>,
    normalize: Option<bool>,
}

impl UpdateTemplateRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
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

    pub fn locale(mut self, value: UpdateTemplateRequestLocale) -> Self {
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

    /// Consumes the builder and constructs a [`UpdateTemplateRequest`].
    pub fn build(self) -> Result<UpdateTemplateRequest, BuildError> {
        Ok(UpdateTemplateRequest {
            name: self.name,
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
