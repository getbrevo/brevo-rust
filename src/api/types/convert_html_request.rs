pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConvertHtmlRequest {
    /// The email HTML to convert. Must not be blank; at most 2 MiB. The whole request body is limited to 5 MiB.
    #[serde(default)]
    pub html: String,
    /// Rewrite the HTML into shapes the converter understands before converting it. Defaults to `true`; leave it on unless the HTML must be converted as written. HTML larger than 128 KiB is never normalized; `normalizer.warning` then says so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalize: Option<bool>,
    /// Shape of `design` in the response. `json` (default) returns an object that can be passed unmodified as `newsletterContent` to `POST /smtp/template/user-templates` or `PUT /smtp/template/user-templates/{templateId}`. `yaml` returns the same design as a YAML string, easier to read but not accepted by those endpoints. To save HTML as a template, send it as `html` to those endpoints instead of copying `design`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<ConvertHtmlRequestFormat>,
    /// Email subject stored on the design
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Template name stored on the design
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl ConvertHtmlRequest {
    pub fn builder() -> ConvertHtmlRequestBuilder {
        <ConvertHtmlRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConvertHtmlRequestBuilder {
    html: Option<String>,
    normalize: Option<bool>,
    format: Option<ConvertHtmlRequestFormat>,
    subject: Option<String>,
    name: Option<String>,
}

impl ConvertHtmlRequestBuilder {
    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.html = Some(value.into());
        self
    }

    pub fn normalize(mut self, value: bool) -> Self {
        self.normalize = Some(value);
        self
    }

    pub fn format(mut self, value: ConvertHtmlRequestFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConvertHtmlRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`html`](ConvertHtmlRequestBuilder::html)
    pub fn build(self) -> Result<ConvertHtmlRequest, BuildError> {
        Ok(ConvertHtmlRequest {
            html: self.html.ok_or_else(|| BuildError::missing_field("html"))?,
            normalize: self.normalize,
            format: self.format,
            subject: self.subject,
            name: self.name,
        })
    }
}
