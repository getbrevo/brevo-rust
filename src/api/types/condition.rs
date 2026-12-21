pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum Condition {
    #[serde(rename = "contactAttribute")]
    #[non_exhaustive]
    ContactAttribute {
        #[serde(default)]
        attribute: String,
        filter: Filter,
    },

    #[serde(rename = "contactProperty")]
    #[non_exhaustive]
    ContactProperty {
        property: String,
        filter: TextFilter,
    },

    #[serde(rename = "listMembership")]
    #[non_exhaustive]
    ListMembership {
        operator: MembershipOperator,
        #[serde(rename = "listIds")]
        #[serde(skip_serializing_if = "Option::is_none")]
        list_ids: Option<Vec<i64>>,
    },

    #[serde(rename = "consentGroupMembership")]
    #[non_exhaustive]
    ConsentGroupMembership {
        operator: MembershipOperator,
        #[serde(rename = "consentGroupIds")]
        #[serde(skip_serializing_if = "Option::is_none")]
        consent_group_ids: Option<Vec<i64>>,
    },

    #[serde(rename = "subscriptionStatus")]
    #[non_exhaustive]
    SubscriptionStatus {
        channel: Channel,
        status: SubscriptionStatus,
    },

    #[serde(rename = "emailActivity")]
    #[non_exhaustive]
    EmailActivity {
        activity: EmailActivity,
        #[serde(rename = "campaignType")]
        #[serde(skip_serializing_if = "Option::is_none")]
        campaign_type: Option<CampaignType>,
        #[serde(skip_serializing_if = "Option::is_none")]
        performed: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        #[serde(rename = "campaignIds")]
        #[serde(skip_serializing_if = "Option::is_none")]
        campaign_ids: Option<CampaignIdFilter>,
        #[serde(skip_serializing_if = "Option::is_none")]
        tags: Option<TagFilter>,
        #[serde(rename = "linkUrl")]
        #[serde(skip_serializing_if = "Option::is_none")]
        link_url: Option<TextFilter>,
        #[serde(rename = "includeAppleMpp")]
        #[serde(skip_serializing_if = "Option::is_none")]
        include_apple_mpp: Option<bool>,
    },

    #[serde(rename = "smsActivity")]
    #[non_exhaustive]
    SmsActivity {
        activity: SmsActivity,
        #[serde(skip_serializing_if = "Option::is_none")]
        performed: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        #[serde(rename = "campaignIds")]
        #[serde(skip_serializing_if = "Option::is_none")]
        campaign_ids: Option<CampaignIdFilter>,
    },

    #[serde(rename = "whatsappActivity")]
    #[non_exhaustive]
    WhatsappActivity {
        activity: WhatsappActivity,
        #[serde(skip_serializing_if = "Option::is_none")]
        performed: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        #[serde(rename = "campaignIds")]
        #[serde(skip_serializing_if = "Option::is_none")]
        campaign_ids: Option<CampaignIdFilter>,
    },

    #[serde(rename = "event")]
    #[non_exhaustive]
    Event {
        #[serde(rename = "eventName")]
        #[serde(default)]
        event_name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        source: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        performed: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        #[serde(rename = "propertyFilters")]
        #[serde(skip_serializing_if = "Option::is_none")]
        property_filters: Option<Vec<PropertyFilter>>,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl Condition {
    pub fn contact_attribute(attribute: String, filter: Filter) -> Self {
        Self::ContactAttribute { attribute, filter }
    }

    pub fn contact_property(property: String, filter: TextFilter) -> Self {
        Self::ContactProperty { property, filter }
    }

    pub fn list_membership(operator: MembershipOperator) -> Self {
        Self::ListMembership {
            operator,
            list_ids: None,
        }
    }

    pub fn consent_group_membership(operator: MembershipOperator) -> Self {
        Self::ConsentGroupMembership {
            operator,
            consent_group_ids: None,
        }
    }

    pub fn subscription_status(channel: Channel, status: SubscriptionStatus) -> Self {
        Self::SubscriptionStatus { channel, status }
    }

    pub fn email_activity(activity: EmailActivity, timeframe: ActivityTimeframe) -> Self {
        Self::EmailActivity {
            activity,
            campaign_type: None,
            performed: None,
            occurrence: None,
            timeframe,
            campaign_ids: None,
            tags: None,
            link_url: None,
            include_apple_mpp: None,
        }
    }

    pub fn sms_activity(activity: SmsActivity, timeframe: ActivityTimeframe) -> Self {
        Self::SmsActivity {
            activity,
            performed: None,
            occurrence: None,
            timeframe,
            campaign_ids: None,
        }
    }

    pub fn whatsapp_activity(activity: WhatsappActivity, timeframe: ActivityTimeframe) -> Self {
        Self::WhatsappActivity {
            activity,
            performed: None,
            occurrence: None,
            timeframe,
            campaign_ids: None,
        }
    }

    pub fn event(event_name: String, timeframe: ActivityTimeframe) -> Self {
        Self::Event {
            event_name,
            source: None,
            performed: None,
            occurrence: None,
            timeframe,
            property_filters: None,
        }
    }

    pub fn list_membership_with_list_ids(operator: MembershipOperator, list_ids: Vec<i64>) -> Self {
        Self::ListMembership {
            operator,
            list_ids: Some(list_ids),
        }
    }

    pub fn consent_group_membership_with_consent_group_ids(
        operator: MembershipOperator,
        consent_group_ids: Vec<i64>,
    ) -> Self {
        Self::ConsentGroupMembership {
            operator,
            consent_group_ids: Some(consent_group_ids),
        }
    }

    pub fn email_activity_with_campaign_type(
        activity: EmailActivity,
        campaign_type: CampaignType,
        performed: Option<bool>,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        campaign_ids: Option<CampaignIdFilter>,
        tags: Option<TagFilter>,
        link_url: Option<TextFilter>,
        include_apple_mpp: Option<bool>,
    ) -> Self {
        Self::EmailActivity {
            activity,
            campaign_type: Some(campaign_type),
            performed,
            occurrence,
            timeframe,
            campaign_ids,
            tags,
            link_url,
            include_apple_mpp,
        }
    }

    pub fn email_activity_with_performed(
        activity: EmailActivity,
        campaign_type: Option<CampaignType>,
        performed: bool,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        campaign_ids: Option<CampaignIdFilter>,
        tags: Option<TagFilter>,
        link_url: Option<TextFilter>,
        include_apple_mpp: Option<bool>,
    ) -> Self {
        Self::EmailActivity {
            activity,
            campaign_type,
            performed: Some(performed),
            occurrence,
            timeframe,
            campaign_ids,
            tags,
            link_url,
            include_apple_mpp,
        }
    }

    pub fn email_activity_with_occurrence(
        activity: EmailActivity,
        campaign_type: Option<CampaignType>,
        performed: Option<bool>,
        occurrence: Occurrence,
        timeframe: ActivityTimeframe,
        campaign_ids: Option<CampaignIdFilter>,
        tags: Option<TagFilter>,
        link_url: Option<TextFilter>,
        include_apple_mpp: Option<bool>,
    ) -> Self {
        Self::EmailActivity {
            activity,
            campaign_type,
            performed,
            occurrence: Some(occurrence),
            timeframe,
            campaign_ids,
            tags,
            link_url,
            include_apple_mpp,
        }
    }

    pub fn email_activity_with_campaign_ids(
        activity: EmailActivity,
        campaign_type: Option<CampaignType>,
        performed: Option<bool>,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        campaign_ids: CampaignIdFilter,
        tags: Option<TagFilter>,
        link_url: Option<TextFilter>,
        include_apple_mpp: Option<bool>,
    ) -> Self {
        Self::EmailActivity {
            activity,
            campaign_type,
            performed,
            occurrence,
            timeframe,
            campaign_ids: Some(campaign_ids),
            tags,
            link_url,
            include_apple_mpp,
        }
    }

    pub fn email_activity_with_tags(
        activity: EmailActivity,
        campaign_type: Option<CampaignType>,
        performed: Option<bool>,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        campaign_ids: Option<CampaignIdFilter>,
        tags: TagFilter,
        link_url: Option<TextFilter>,
        include_apple_mpp: Option<bool>,
    ) -> Self {
        Self::EmailActivity {
            activity,
            campaign_type,
            performed,
            occurrence,
            timeframe,
            campaign_ids,
            tags: Some(tags),
            link_url,
            include_apple_mpp,
        }
    }

    pub fn email_activity_with_link_url(
        activity: EmailActivity,
        campaign_type: Option<CampaignType>,
        performed: Option<bool>,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        campaign_ids: Option<CampaignIdFilter>,
        tags: Option<TagFilter>,
        link_url: TextFilter,
        include_apple_mpp: Option<bool>,
    ) -> Self {
        Self::EmailActivity {
            activity,
            campaign_type,
            performed,
            occurrence,
            timeframe,
            campaign_ids,
            tags,
            link_url: Some(link_url),
            include_apple_mpp,
        }
    }

    pub fn email_activity_with_include_apple_mpp(
        activity: EmailActivity,
        campaign_type: Option<CampaignType>,
        performed: Option<bool>,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        campaign_ids: Option<CampaignIdFilter>,
        tags: Option<TagFilter>,
        link_url: Option<TextFilter>,
        include_apple_mpp: bool,
    ) -> Self {
        Self::EmailActivity {
            activity,
            campaign_type,
            performed,
            occurrence,
            timeframe,
            campaign_ids,
            tags,
            link_url,
            include_apple_mpp: Some(include_apple_mpp),
        }
    }

    pub fn sms_activity_with_performed(
        activity: SmsActivity,
        performed: bool,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        campaign_ids: Option<CampaignIdFilter>,
    ) -> Self {
        Self::SmsActivity {
            activity,
            performed: Some(performed),
            occurrence,
            timeframe,
            campaign_ids,
        }
    }

    pub fn sms_activity_with_occurrence(
        activity: SmsActivity,
        performed: Option<bool>,
        occurrence: Occurrence,
        timeframe: ActivityTimeframe,
        campaign_ids: Option<CampaignIdFilter>,
    ) -> Self {
        Self::SmsActivity {
            activity,
            performed,
            occurrence: Some(occurrence),
            timeframe,
            campaign_ids,
        }
    }

    pub fn sms_activity_with_campaign_ids(
        activity: SmsActivity,
        performed: Option<bool>,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        campaign_ids: CampaignIdFilter,
    ) -> Self {
        Self::SmsActivity {
            activity,
            performed,
            occurrence,
            timeframe,
            campaign_ids: Some(campaign_ids),
        }
    }

    pub fn whatsapp_activity_with_performed(
        activity: WhatsappActivity,
        performed: bool,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        campaign_ids: Option<CampaignIdFilter>,
    ) -> Self {
        Self::WhatsappActivity {
            activity,
            performed: Some(performed),
            occurrence,
            timeframe,
            campaign_ids,
        }
    }

    pub fn whatsapp_activity_with_occurrence(
        activity: WhatsappActivity,
        performed: Option<bool>,
        occurrence: Occurrence,
        timeframe: ActivityTimeframe,
        campaign_ids: Option<CampaignIdFilter>,
    ) -> Self {
        Self::WhatsappActivity {
            activity,
            performed,
            occurrence: Some(occurrence),
            timeframe,
            campaign_ids,
        }
    }

    pub fn whatsapp_activity_with_campaign_ids(
        activity: WhatsappActivity,
        performed: Option<bool>,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        campaign_ids: CampaignIdFilter,
    ) -> Self {
        Self::WhatsappActivity {
            activity,
            performed,
            occurrence,
            timeframe,
            campaign_ids: Some(campaign_ids),
        }
    }

    pub fn event_with_source(
        event_name: String,
        source: String,
        performed: Option<bool>,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        property_filters: Option<Vec<PropertyFilter>>,
    ) -> Self {
        Self::Event {
            event_name,
            source: Some(source),
            performed,
            occurrence,
            timeframe,
            property_filters,
        }
    }

    pub fn event_with_performed(
        event_name: String,
        source: Option<String>,
        performed: bool,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        property_filters: Option<Vec<PropertyFilter>>,
    ) -> Self {
        Self::Event {
            event_name,
            source,
            performed: Some(performed),
            occurrence,
            timeframe,
            property_filters,
        }
    }

    pub fn event_with_occurrence(
        event_name: String,
        source: Option<String>,
        performed: Option<bool>,
        occurrence: Occurrence,
        timeframe: ActivityTimeframe,
        property_filters: Option<Vec<PropertyFilter>>,
    ) -> Self {
        Self::Event {
            event_name,
            source,
            performed,
            occurrence: Some(occurrence),
            timeframe,
            property_filters,
        }
    }

    pub fn event_with_property_filters(
        event_name: String,
        source: Option<String>,
        performed: Option<bool>,
        occurrence: Option<Occurrence>,
        timeframe: ActivityTimeframe,
        property_filters: Vec<PropertyFilter>,
    ) -> Self {
        Self::Event {
            event_name,
            source,
            performed,
            occurrence,
            timeframe,
            property_filters: Some(property_filters),
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
