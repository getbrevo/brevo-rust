pub use crate::prelude::*;

/// Optional. Whether a contact can enter the automation again: `{"allowed": true, "delay": "P1D"}`. Omitted = each contact runs this workflow at most once, ever. Set allowed:true (optionally delay) for recurring intents like every order/visit/week/year. `delay` is one ISO 8601 unit (P1M, P2W, P3D, PT5H, PT30M, at most 12 months), the minimum time before the same contact can enter again. Send `delay` only with `allowed: true`; it is refused otherwise. Without `allowed: true`, validate and create return a `reentry_recommended` warning for each order_created, cart_updated, page_visited, contact_match_one_segment or anniversary trigger.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateWorkflowRequestReentry {
    /// Contacts can enter the automation again. Omitted or false = each contact runs this workflow at most once, ever.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed: Option<bool>,
    /// Minimum time before a contact can enter again, one ISO 8601 unit such as P1D
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<String>,
}

impl CreateWorkflowRequestReentry {
    pub fn builder() -> CreateWorkflowRequestReentryBuilder {
        <CreateWorkflowRequestReentryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateWorkflowRequestReentryBuilder {
    allowed: Option<bool>,
    delay: Option<String>,
}

impl CreateWorkflowRequestReentryBuilder {
    pub fn allowed(mut self, value: bool) -> Self {
        self.allowed = Some(value);
        self
    }

    pub fn delay(mut self, value: impl Into<String>) -> Self {
        self.delay = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateWorkflowRequestReentry`].
    pub fn build(self) -> Result<CreateWorkflowRequestReentry, BuildError> {
        Ok(CreateWorkflowRequestReentry {
            allowed: self.allowed,
            delay: self.delay,
        })
    }
}
