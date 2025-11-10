use chrono::{ DateTime, Utc };
use serde::{ Deserialize, Serialize };

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceSensorDataModel {
    pub uuid: String,
    pub value: f32,
    pub date: DateTime<Utc>,
}
