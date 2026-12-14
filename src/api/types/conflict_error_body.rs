pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ConflictErrorBody {
    /// Error code displayed in case of a failure
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Readable message associated to the failure
    #[serde(default)]
    pub message: String,
    /// version_conflict only. The automation's current version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_version: Option<String>,
    /// unsupported_workflow only. The parts the public API cannot express, each `{kind (trigger, step or workflow), id, type, reason}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsupported: Option<Vec<HashMap<String, serde_json::Value>>>,
    /// contacts_would_exit only. `{"waiting_contacts", "steps": [{id, type, waiting_contacts}]}`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact: Option<HashMap<String, serde_json::Value>>,
}

impl ConflictErrorBody {
    pub fn builder() -> ConflictErrorBodyBuilder {
        <ConflictErrorBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConflictErrorBodyBuilder {
    code: Option<String>,
    message: Option<String>,
    current_version: Option<String>,
    unsupported: Option<Vec<HashMap<String, serde_json::Value>>>,
    impact: Option<HashMap<String, serde_json::Value>>,
}

impl ConflictErrorBodyBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn current_version(mut self, value: impl Into<String>) -> Self {
        self.current_version = Some(value.into());
        self
    }

    pub fn unsupported(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.unsupported = Some(value);
        self
    }

    pub fn impact(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.impact = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConflictErrorBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](ConflictErrorBodyBuilder::message)
    pub fn build(self) -> Result<ConflictErrorBody, BuildError> {
        Ok(ConflictErrorBody {
            code: self.code,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            current_version: self.current_version,
            unsupported: self.unsupported,
            impact: self.impact,
        })
    }
}
