use serde::{ Deserialize, Serialize };
use crate::model::device::DeviceModel;

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct DevicesResponseModel {
    pub devices: Vec<DeviceModel>,
}
