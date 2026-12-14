pub use crate::prelude::*;

/// JSON Schema of one trigger object (for `triggers[]`) or one step object (for `steps[]`), with `title` (the type), `description`, `x-kind` (`trigger` or `step`), `properties`, `required` and `additionalProperties: false`. A field with `x-lookup` takes an ID from another resource; the value names that lookup (see the operation description).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetAutomationStepSchemaResponse {
    /// The type name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What the trigger or step does
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// trigger or step
    #[serde(rename = "x-kind")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_kind: Option<GetAutomationStepSchemaResponseXKind>,
    /// Always object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// The fields of the trigger or step object, as JSON Schema
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<HashMap<String, serde_json::Value>>,
    /// Fields that must be sent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<Vec<String>>,
    /// Always false. Unknown fields are refused.
    #[serde(rename = "additionalProperties")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_properties: Option<bool>,
}

impl GetAutomationStepSchemaResponse {
    pub fn builder() -> GetAutomationStepSchemaResponseBuilder {
        <GetAutomationStepSchemaResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAutomationStepSchemaResponseBuilder {
    title: Option<String>,
    description: Option<String>,
    x_kind: Option<GetAutomationStepSchemaResponseXKind>,
    r#type: Option<String>,
    properties: Option<HashMap<String, serde_json::Value>>,
    required: Option<Vec<String>>,
    additional_properties: Option<bool>,
}

impl GetAutomationStepSchemaResponseBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn x_kind(mut self, value: GetAutomationStepSchemaResponseXKind) -> Self {
        self.x_kind = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn properties(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.properties = Some(value);
        self
    }

    pub fn required(mut self, value: Vec<String>) -> Self {
        self.required = Some(value);
        self
    }

    pub fn additional_properties(mut self, value: bool) -> Self {
        self.additional_properties = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetAutomationStepSchemaResponse`].
    pub fn build(self) -> Result<GetAutomationStepSchemaResponse, BuildError> {
        Ok(GetAutomationStepSchemaResponse {
            title: self.title,
            description: self.description,
            x_kind: self.x_kind,
            r#type: self.r#type,
            properties: self.properties,
            required: self.required,
            additional_properties: self.additional_properties,
        })
    }
}
