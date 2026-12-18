pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CorporateSubAccountApiKeyList {
    /// API keys of the sub-account. Deleted keys are not returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<CorporateSubAccountApiKey>>,
    /// Number of keys returned
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
}

impl CorporateSubAccountApiKeyList {
    pub fn builder() -> CorporateSubAccountApiKeyListBuilder {
        <CorporateSubAccountApiKeyListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CorporateSubAccountApiKeyListBuilder {
    keys: Option<Vec<CorporateSubAccountApiKey>>,
    count: Option<i64>,
}

impl CorporateSubAccountApiKeyListBuilder {
    pub fn keys(mut self, value: Vec<CorporateSubAccountApiKey>) -> Self {
        self.keys = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CorporateSubAccountApiKeyList`].
    pub fn build(self) -> Result<CorporateSubAccountApiKeyList, BuildError> {
        Ok(CorporateSubAccountApiKeyList {
            keys: self.keys,
            count: self.count,
        })
    }
}
