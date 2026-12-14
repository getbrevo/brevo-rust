pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ValidateWorkflowRequestTriggersItem {
    /// Only with `workflow_id` (a dry run of an edit). The integer id of an existing trigger, as `GET /automation/workflows/{workflowId}` returns it, keeps that trigger. Without an id, or with a text label, the trigger is new. With `workflow_id`, a label written as a whole number, such as "3", is the id 3: it names the existing trigger 3, or is refused with `unknown_trigger_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<ValidateWorkflowRequestTriggersItemId>,
    /// Trigger type, as listed by `GET /automation/catalog`
    pub r#type: ValidateWorkflowRequestTriggersItemType,
    /// added_to_lists and removed_from_lists only. Lists that start the automation when a contact is added to one of them (added_to_lists) or removed from one of them (removed_from_lists), each `{"id", "name"}` from `GET /contacts/lists`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<Vec<ValidateWorkflowRequestTriggersItemListsItem>>,
    /// custom_event only. Name of the custom event, at most 100 characters; one of `event_names` from `GET /automation/catalog`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_name: Option<String>,
    /// contact_match_one_segment only. The segment, `{"id", "name"}` from `GET /contacts/segments`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment: Option<ValidateWorkflowRequestTriggersItemSegment>,
    /// contact_match_one_segment and anniversary. When the trigger runs. `time` (24-hour H:MM or HH:MM, for example 9:00, 09:00 or 14:30) and `timezone` (IANA, for example Europe/Paris) are required. contact_match_one_segment also takes `interval` (daily, weekly, monthly, yearly; daily when omitted) and only the fields that interval uses: daily `weekdays_only`; weekly `day_of_week` (required, ISO 1=Monday ... 7=Sunday); monthly `repeat_on` (required: first_day_of_month, last_day_of_month, specific_date_of_month or specific_day_of_week); yearly `month` (required, 1 to 12) and `repeat_on`. With repeat_on specific_date_of_month, `date_of_month` (1 to 31) is required; with specific_day_of_week, `week_of_month` (first, second, third, fourth, last) and `day_of_week` are; first_day_of_month and last_day_of_month take neither. A field the interval does not use is refused with invalid_value, an explicit 0 included, and in a yearly schedule date_of_month must exist in month (at most 29 in February, 30 in April, June, September and November). Errors point at the field, for example triggers[0].schedule.day_of_week. anniversary takes only time and timezone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<HashMap<String, serde_json::Value>>,
    /// anniversary only. Name of a date attribute, from `GET /contacts/attributes`; send the exact name: an exact match wins, a unique case-insensitive match is rewritten to the account's name, and names that differ only in case are refused with invalid_value listing them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute: Option<String>,
    /// anniversary only. On the date, or before or after it by `offset`. Only the day and month are compared, so the trigger matches every year; a yearly send needs `reentry` allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub when: Option<ValidateWorkflowRequestTriggersItemWhen>,
    /// anniversary only. Required with before_the_date and after_the_date, not used with same_day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<ValidateWorkflowRequestTriggersItemOffset>,
}

impl ValidateWorkflowRequestTriggersItem {
    pub fn builder() -> ValidateWorkflowRequestTriggersItemBuilder {
        <ValidateWorkflowRequestTriggersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ValidateWorkflowRequestTriggersItemBuilder {
    id: Option<ValidateWorkflowRequestTriggersItemId>,
    r#type: Option<ValidateWorkflowRequestTriggersItemType>,
    lists: Option<Vec<ValidateWorkflowRequestTriggersItemListsItem>>,
    event_name: Option<String>,
    segment: Option<ValidateWorkflowRequestTriggersItemSegment>,
    schedule: Option<HashMap<String, serde_json::Value>>,
    attribute: Option<String>,
    when: Option<ValidateWorkflowRequestTriggersItemWhen>,
    offset: Option<ValidateWorkflowRequestTriggersItemOffset>,
}

impl ValidateWorkflowRequestTriggersItemBuilder {
    pub fn id(mut self, value: ValidateWorkflowRequestTriggersItemId) -> Self {
        self.id = Some(value);
        self
    }

    pub fn r#type(mut self, value: ValidateWorkflowRequestTriggersItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn lists(mut self, value: Vec<ValidateWorkflowRequestTriggersItemListsItem>) -> Self {
        self.lists = Some(value);
        self
    }

    pub fn event_name(mut self, value: impl Into<String>) -> Self {
        self.event_name = Some(value.into());
        self
    }

    pub fn segment(mut self, value: ValidateWorkflowRequestTriggersItemSegment) -> Self {
        self.segment = Some(value);
        self
    }

    pub fn schedule(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.schedule = Some(value);
        self
    }

    pub fn attribute(mut self, value: impl Into<String>) -> Self {
        self.attribute = Some(value.into());
        self
    }

    pub fn when(mut self, value: ValidateWorkflowRequestTriggersItemWhen) -> Self {
        self.when = Some(value);
        self
    }

    pub fn offset(mut self, value: ValidateWorkflowRequestTriggersItemOffset) -> Self {
        self.offset = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ValidateWorkflowRequestTriggersItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](ValidateWorkflowRequestTriggersItemBuilder::r#type)
    pub fn build(self) -> Result<ValidateWorkflowRequestTriggersItem, BuildError> {
        Ok(ValidateWorkflowRequestTriggersItem {
            id: self.id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            lists: self.lists,
            event_name: self.event_name,
            segment: self.segment,
            schedule: self.schedule,
            attribute: self.attribute,
            when: self.when,
            offset: self.offset,
        })
    }
}
