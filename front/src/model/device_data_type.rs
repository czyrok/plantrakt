use chrono::Local;
use serde::{ Deserialize, Serialize };

use super::device_sensor_data::{ DeviceSensorDataModel };

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceDataTypeModel {
    pub uuid: String,
    #[serde(rename = "type")]
    pub data_type: String,
    #[serde(rename = "valueType")]
    pub value_type: String,
    #[serde(rename = "valueMin")]
    pub value_min: f32,
    #[serde(rename = "valueMax")]
    pub value_max: f32,
    #[serde(rename = "deviceSensorData")]
    pub device_sensor_data: Vec<DeviceSensorDataModel>,
}

impl DeviceDataTypeModel {
    pub fn get_chart_x_axis_data(&self) -> Vec<String> {
        let chart_x_axis_data = self.device_sensor_data
            .iter()
            .map(|device_sensor_data| {
                let sensor_data_date = device_sensor_data.date;

                return sensor_data_date.with_timezone(&Local).format("%H:%M").to_string();
            })
            .collect();

        chart_x_axis_data
    }

    pub fn get_chart_series_data(&self) -> Vec<f32> {
        let chart_series = self.device_sensor_data
            .iter()
            .map(|device_sensor_data| device_sensor_data.value)
            .collect();

        chart_series
    }
}
