use serde::{ Deserialize, Serialize };

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct DeviceSynchronisationResponseModel {
    pub code: String,
}
