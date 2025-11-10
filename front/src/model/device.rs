use chrono::{ DateTime, Utc };
use serde::{ Deserialize, Serialize };

use super::device_data_type::DeviceDataTypeModel;

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceModel {
    pub uuid: String,
    pub name: String,
    #[serde(rename = "lastTriggering")]
    pub last_triggering: Option<DateTime<Utc>>,
    #[serde(rename = "isActivate")]
    pub is_activate: bool,
    pub data: Option<Vec<DeviceDataTypeModel>>,
}
