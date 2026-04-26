use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowSchedule {
    #[serde(rename = "dayOfMonthToRun")]
    pub day_of_month_to_run: Option<i32>,
    #[serde(rename = "daysOfWeekToRun")]
    pub days_of_week_to_run: Option<String>,
    #[serde(rename = "endDate")]
    pub end_date: Option<String>,
    #[serde(rename = "endTime")]
    pub end_time: Option<String>,
    pub frequency: Option<String>,
    #[serde(rename = "frequencyNumber")]
    pub frequency_number: Option<i32>,
    #[serde(rename = "startDate")]
    pub start_date: Option<String>,
    #[serde(rename = "startTime")]
    pub start_time: Option<String>,
}
