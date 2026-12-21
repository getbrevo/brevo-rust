pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ErrorDetail {
    #[serde(default)]
    pub path: String,
    /// We may add new codes over time, so handle codes that are not listed. Current values: `required`, `unknown_condition_type`, `unknown_field`, `out_of_range`, `invalid_value`, `invalid_operator_value`, `invalid_range`, `conflicting_fields`, `performed_not_allowed`, `field_not_allowed_for_activity`, `filter_type_mismatch`, `unknown_attribute`, `unknown_category_value`, `unknown_list`, `unknown_folder`, `unknown_consent_group`, `unknown_campaign`, `unknown_event`, `unknown_event_property`, `campaign_type_mismatch`, `ambiguous_event_source`, `property_filters_not_supported`, `feature_not_enabled`, `too_many_conditions`, `too_many_values`, `duplicate_name`.
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub message: String,
}

impl ErrorDetail {
    pub fn builder() -> ErrorDetailBuilder {
        <ErrorDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ErrorDetailBuilder {
    path: Option<String>,
    code: Option<String>,
    message: Option<String>,
}

impl ErrorDetailBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ErrorDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](ErrorDetailBuilder::path)
    /// - [`code`](ErrorDetailBuilder::code)
    /// - [`message`](ErrorDetailBuilder::message)
    pub fn build(self) -> Result<ErrorDetail, BuildError> {
        Ok(ErrorDetail {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
