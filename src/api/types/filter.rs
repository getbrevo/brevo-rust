pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum Filter {
    #[serde(rename = "text")]
    #[non_exhaustive]
    Text {
        operator: TextValueOperator,
        #[serde(skip_serializing_if = "Option::is_none")]
        values: Option<Vec<String>>,
    },

    #[serde(rename = "number")]
    #[non_exhaustive]
    Number {
        operator: NumberCompareOperator,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[serde(default)]
        #[serde(with = "crate::core::number_serializers::option")]
        value: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[serde(default)]
        #[serde(with = "crate::core::number_serializers::option")]
        min: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[serde(default)]
        #[serde(with = "crate::core::number_serializers::option")]
        max: Option<f64>,
    },

    #[serde(rename = "boolean")]
    #[non_exhaustive]
    Boolean {
        operator: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<bool>,
    },

    #[serde(rename = "category")]
    #[non_exhaustive]
    Category {
        operator: ChoiceOperator,
        #[serde(skip_serializing_if = "Option::is_none")]
        values: Option<Vec<String>>,
    },

    #[serde(rename = "multipleCategory")]
    #[non_exhaustive]
    MultipleCategory {
        operator: ChoiceOperator,
        #[serde(skip_serializing_if = "Option::is_none")]
        values: Option<Vec<String>>,
    },

    #[serde(rename = "date")]
    #[non_exhaustive]
    Date {
        operator: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        timeframe: Option<DateTimeframe>,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl Filter {
    pub fn text(operator: TextValueOperator) -> Self {
        Self::Text {
            operator,
            values: None,
        }
    }

    pub fn number(operator: NumberCompareOperator) -> Self {
        Self::Number {
            operator,
            value: None,
            min: None,
            max: None,
        }
    }

    pub fn boolean(operator: String) -> Self {
        Self::Boolean {
            operator,
            value: None,
        }
    }

    pub fn category(operator: ChoiceOperator) -> Self {
        Self::Category {
            operator,
            values: None,
        }
    }

    pub fn multiple_category(operator: ChoiceOperator) -> Self {
        Self::MultipleCategory {
            operator,
            values: None,
        }
    }

    pub fn date(operator: String) -> Self {
        Self::Date {
            operator,
            timeframe: None,
        }
    }

    pub fn text_with_values(operator: TextValueOperator, values: Vec<String>) -> Self {
        Self::Text {
            operator,
            values: Some(values),
        }
    }

    pub fn number_with_value(
        operator: NumberCompareOperator,
        value: f64,
        min: Option<f64>,
        max: Option<f64>,
    ) -> Self {
        Self::Number {
            operator,
            value: Some(value),
            min,
            max,
        }
    }

    pub fn number_with_min(
        operator: NumberCompareOperator,
        value: Option<f64>,
        min: f64,
        max: Option<f64>,
    ) -> Self {
        Self::Number {
            operator,
            value,
            min: Some(min),
            max,
        }
    }

    pub fn number_with_max(
        operator: NumberCompareOperator,
        value: Option<f64>,
        min: Option<f64>,
        max: f64,
    ) -> Self {
        Self::Number {
            operator,
            value,
            min,
            max: Some(max),
        }
    }

    pub fn boolean_with_value(operator: String, value: bool) -> Self {
        Self::Boolean {
            operator,
            value: Some(value),
        }
    }

    pub fn category_with_values(operator: ChoiceOperator, values: Vec<String>) -> Self {
        Self::Category {
            operator,
            values: Some(values),
        }
    }

    pub fn multiple_category_with_values(operator: ChoiceOperator, values: Vec<String>) -> Self {
        Self::MultipleCategory {
            operator,
            values: Some(values),
        }
    }

    pub fn date_with_timeframe(operator: String, timeframe: DateTimeframe) -> Self {
        Self::Date {
            operator,
            timeframe: Some(timeframe),
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
