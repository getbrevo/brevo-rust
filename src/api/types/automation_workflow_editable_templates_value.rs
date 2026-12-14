pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowEditableTemplatesValue {
    /// The template the step sends (its copy)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<i64>,
    /// Left out when the template is missing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Left out when the template is missing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// The template it was copied from, when known
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_template_id: Option<i64>,
}

impl AutomationWorkflowEditableTemplatesValue {
    pub fn builder() -> AutomationWorkflowEditableTemplatesValueBuilder {
        <AutomationWorkflowEditableTemplatesValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowEditableTemplatesValueBuilder {
    template_id: Option<i64>,
    name: Option<String>,
    subject: Option<String>,
    source_template_id: Option<i64>,
}

impl AutomationWorkflowEditableTemplatesValueBuilder {
    pub fn template_id(mut self, value: i64) -> Self {
        self.template_id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn source_template_id(mut self, value: i64) -> Self {
        self.source_template_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowEditableTemplatesValue`].
    pub fn build(self) -> Result<AutomationWorkflowEditableTemplatesValue, BuildError> {
        Ok(AutomationWorkflowEditableTemplatesValue {
            template_id: self.template_id,
            name: self.name,
            subject: self.subject,
            source_template_id: self.source_template_id,
        })
    }
}
