use serde::{ Deserialize, Serialize };

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct ErrorResponseModel {
    pub message: String,
    pub error: Option<String>,
    #[serde(rename = "statusCode")]
    pub status_code: u16,
}
