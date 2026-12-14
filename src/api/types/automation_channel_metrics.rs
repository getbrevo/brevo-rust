pub use crate::prelude::*;

/// Message metrics of a channel or step. A metric the channel does not report is `null`: SMS reports clicks and unsubscribes, WhatsApp unsubscribes, push clicks and unique clicks, and email all of them. Rates are fractions between 0 and 1, `null` when their denominator is 0; open, click-through, unsubscribe and spam complaint rates are over delivered messages, click-to-open over unique opens.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutomationChannelMetrics {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivered: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deliverability_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opens: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_opens: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clicks: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique_clicks: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub click_through_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub click_to_open_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_bounces: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hard_bounces: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribes: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribe_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spam_complaints: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spam_complaint_rate: Option<f64>,
    /// Contacts whose opens cannot be tracked (email only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub untrackable_contacts: Option<i64>,
}

impl AutomationChannelMetrics {
    pub fn builder() -> AutomationChannelMetricsBuilder {
        <AutomationChannelMetricsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationChannelMetricsBuilder {
    sent: Option<i64>,
    delivered: Option<i64>,
    deliverability_rate: Option<f64>,
    opens: Option<i64>,
    unique_opens: Option<i64>,
    open_rate: Option<f64>,
    clicks: Option<i64>,
    unique_clicks: Option<i64>,
    click_through_rate: Option<f64>,
    click_to_open_rate: Option<f64>,
    soft_bounces: Option<i64>,
    hard_bounces: Option<i64>,
    unsubscribes: Option<i64>,
    unsubscribe_rate: Option<f64>,
    spam_complaints: Option<i64>,
    spam_complaint_rate: Option<f64>,
    untrackable_contacts: Option<i64>,
}

impl AutomationChannelMetricsBuilder {
    pub fn sent(mut self, value: i64) -> Self {
        self.sent = Some(value);
        self
    }

    pub fn delivered(mut self, value: i64) -> Self {
        self.delivered = Some(value);
        self
    }

    pub fn deliverability_rate(mut self, value: f64) -> Self {
        self.deliverability_rate = Some(value);
        self
    }

    pub fn opens(mut self, value: i64) -> Self {
        self.opens = Some(value);
        self
    }

    pub fn unique_opens(mut self, value: i64) -> Self {
        self.unique_opens = Some(value);
        self
    }

    pub fn open_rate(mut self, value: f64) -> Self {
        self.open_rate = Some(value);
        self
    }

    pub fn clicks(mut self, value: i64) -> Self {
        self.clicks = Some(value);
        self
    }

    pub fn unique_clicks(mut self, value: i64) -> Self {
        self.unique_clicks = Some(value);
        self
    }

    pub fn click_through_rate(mut self, value: f64) -> Self {
        self.click_through_rate = Some(value);
        self
    }

    pub fn click_to_open_rate(mut self, value: f64) -> Self {
        self.click_to_open_rate = Some(value);
        self
    }

    pub fn soft_bounces(mut self, value: i64) -> Self {
        self.soft_bounces = Some(value);
        self
    }

    pub fn hard_bounces(mut self, value: i64) -> Self {
        self.hard_bounces = Some(value);
        self
    }

    pub fn unsubscribes(mut self, value: i64) -> Self {
        self.unsubscribes = Some(value);
        self
    }

    pub fn unsubscribe_rate(mut self, value: f64) -> Self {
        self.unsubscribe_rate = Some(value);
        self
    }

    pub fn spam_complaints(mut self, value: i64) -> Self {
        self.spam_complaints = Some(value);
        self
    }

    pub fn spam_complaint_rate(mut self, value: f64) -> Self {
        self.spam_complaint_rate = Some(value);
        self
    }

    pub fn untrackable_contacts(mut self, value: i64) -> Self {
        self.untrackable_contacts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationChannelMetrics`].
    pub fn build(self) -> Result<AutomationChannelMetrics, BuildError> {
        Ok(AutomationChannelMetrics {
            sent: self.sent,
            delivered: self.delivered,
            deliverability_rate: self.deliverability_rate,
            opens: self.opens,
            unique_opens: self.unique_opens,
            open_rate: self.open_rate,
            clicks: self.clicks,
            unique_clicks: self.unique_clicks,
            click_through_rate: self.click_through_rate,
            click_to_open_rate: self.click_to_open_rate,
            soft_bounces: self.soft_bounces,
            hard_bounces: self.hard_bounces,
            unsubscribes: self.unsubscribes,
            unsubscribe_rate: self.unsubscribe_rate,
            spam_complaints: self.spam_complaints,
            spam_complaint_rate: self.spam_complaint_rate,
            untrackable_contacts: self.untrackable_contacts,
        })
    }
}
