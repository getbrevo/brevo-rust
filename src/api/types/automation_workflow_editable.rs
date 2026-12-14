pub use crate::prelude::*;

/// An automation workflow as an editable body, returned with `format=request`
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutomationWorkflowEditable {
    /// The workflow's current version, also inside `request`
    #[serde(default)]
    pub version: String,
    /// The body of `PUT /automation/workflows/{workflowId}`, with `version`, ready to edit. It keeps each send_email step's source `template_id`, so sending it back unchanged keeps the step's copy of the template.
    #[serde(default)]
    pub request: HashMap<String, serde_json::Value>,
    /// For each send_email step, keyed by its id in `request`: the email it sends
    #[serde(default)]
    pub templates: HashMap<String, AutomationWorkflowEditableTemplatesValue>,
    /// Parts of the workflow the API cannot express. When not empty, the workflow can only be edited in the Brevo automation editor.
    #[serde(default)]
    pub unsupported: Vec<AutomationWorkflowEditableUnsupportedItem>,
    /// Stored settings that `request` does not show and that an update keeps
    #[serde(default)]
    pub preserved: AutomationWorkflowEditablePreserved,
}

impl AutomationWorkflowEditable {
    pub fn builder() -> AutomationWorkflowEditableBuilder {
        <AutomationWorkflowEditableBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowEditableBuilder {
    version: Option<String>,
    request: Option<HashMap<String, serde_json::Value>>,
    templates: Option<HashMap<String, AutomationWorkflowEditableTemplatesValue>>,
    unsupported: Option<Vec<AutomationWorkflowEditableUnsupportedItem>>,
    preserved: Option<AutomationWorkflowEditablePreserved>,
}

impl AutomationWorkflowEditableBuilder {
    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn request(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.request = Some(value);
        self
    }

    pub fn templates(
        mut self,
        value: HashMap<String, AutomationWorkflowEditableTemplatesValue>,
    ) -> Self {
        self.templates = Some(value);
        self
    }

    pub fn unsupported(mut self, value: Vec<AutomationWorkflowEditableUnsupportedItem>) -> Self {
        self.unsupported = Some(value);
        self
    }

    pub fn preserved(mut self, value: AutomationWorkflowEditablePreserved) -> Self {
        self.preserved = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowEditable`].
    /// This method will fail if any of the following fields are not set:
    /// - [`version`](AutomationWorkflowEditableBuilder::version)
    /// - [`request`](AutomationWorkflowEditableBuilder::request)
    /// - [`templates`](AutomationWorkflowEditableBuilder::templates)
    /// - [`unsupported`](AutomationWorkflowEditableBuilder::unsupported)
    /// - [`preserved`](AutomationWorkflowEditableBuilder::preserved)
    pub fn build(self) -> Result<AutomationWorkflowEditable, BuildError> {
        Ok(AutomationWorkflowEditable {
            version: self
                .version
                .ok_or_else(|| BuildError::missing_field("version"))?,
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
            templates: self
                .templates
                .ok_or_else(|| BuildError::missing_field("templates"))?,
            unsupported: self
                .unsupported
                .ok_or_else(|| BuildError::missing_field("unsupported"))?,
            preserved: self
                .preserved
                .ok_or_else(|| BuildError::missing_field("preserved"))?,
        })
    }
}
