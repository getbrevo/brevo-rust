pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum DateTimeframe {
    #[serde(rename = "today")]
    #[non_exhaustive]
    Today {
        #[serde(flatten)]
        data: TodayTimeframe,
    },

    #[serde(rename = "yesterday")]
    #[non_exhaustive]
    Yesterday {
        #[serde(flatten)]
        data: YesterdayTimeframe,
    },

    #[serde(rename = "inTheLast")]
    #[non_exhaustive]
    InTheLast {
        #[serde(flatten)]
        data: InTheLastTimeframe,
    },

    #[serde(rename = "inTheNext")]
    #[non_exhaustive]
    InTheNext {
        #[serde(default)]
        quantity: Quantity,
        unit: TimeUnit,
    },

    #[serde(rename = "moreThanAgo")]
    #[non_exhaustive]
    MoreThanAgo {
        #[serde(flatten)]
        data: MoreThanAgoTimeframe,
    },

    #[serde(rename = "onDate")]
    #[non_exhaustive]
    OnDate {
        #[serde(flatten)]
        data: OnDateTimeframe,
    },

    #[serde(rename = "before")]
    #[non_exhaustive]
    Before {
        #[serde(flatten)]
        data: BeforeTimeframe,
    },

    #[serde(rename = "after")]
    #[non_exhaustive]
    After {
        #[serde(flatten)]
        data: AfterTimeframe,
    },

    #[serde(rename = "between")]
    #[non_exhaustive]
    Between {
        #[serde(flatten)]
        data: BetweenTimeframe,
    },

    #[serde(rename = "betweenDaysAgo")]
    #[non_exhaustive]
    BetweenDaysAgo {
        #[serde(flatten)]
        data: BetweenDaysAgoTimeframe,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl DateTimeframe {
    pub fn today(data: TodayTimeframe) -> Self {
        Self::Today { data }
    }

    pub fn yesterday(data: YesterdayTimeframe) -> Self {
        Self::Yesterday { data }
    }

    pub fn in_the_last(data: InTheLastTimeframe) -> Self {
        Self::InTheLast { data }
    }

    pub fn in_the_next(quantity: Quantity, unit: TimeUnit) -> Self {
        Self::InTheNext { quantity, unit }
    }

    pub fn more_than_ago(data: MoreThanAgoTimeframe) -> Self {
        Self::MoreThanAgo { data }
    }

    pub fn on_date(data: OnDateTimeframe) -> Self {
        Self::OnDate { data }
    }

    pub fn before(data: BeforeTimeframe) -> Self {
        Self::Before { data }
    }

    pub fn after(data: AfterTimeframe) -> Self {
        Self::After { data }
    }

    pub fn between(data: BetweenTimeframe) -> Self {
        Self::Between { data }
    }

    pub fn between_days_ago(data: BetweenDaysAgoTimeframe) -> Self {
        Self::BetweenDaysAgo { data }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
