use serde::{ Deserialize, Serialize };

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct LoginReponseModel {
    pub token: String,
}
